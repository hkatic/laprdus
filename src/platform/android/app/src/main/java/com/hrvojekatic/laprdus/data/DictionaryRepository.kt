package com.hrvojekatic.laprdus.data

import android.content.Context
import com.hrvojekatic.laprdus.data.migration.DictionaryMigrator
import com.hrvojekatic.laprdus.data.migration.LegacyMigrator
import com.hrvojekatic.laprdus.data.migration.MigrationResult
import com.hrvojekatic.laprdus.data.migration.SimulatedMigrationCrashException
import com.hrvojekatic.laprdus.data.storage.LaprdusStorage
import com.hrvojekatic.laprdus.data.storage.StorageLogger
import com.hrvojekatic.laprdus.tts.LaprdusTTS
import com.hrvojekatic.laprdus.tts.Language
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import org.json.JSONException
import java.io.File
import java.nio.ByteBuffer
import java.util.UUID

/**
 * Types of user dictionaries supported by Laprdus. Each type has a file for
 * every language ([fileName]) and one for each language
 * ([fileName] of a language: `user_sl.json`), the names the engine loads
 * (since 2026-12-01). While a language is spoken, the engine takes the
 * entries of its own file before those of the file for every language.
 */
enum class DictionaryType(val fileName: String) {
    /** Main pronunciation dictionary (user.json) */
    MAIN("user.json"),
    /** Spelling dictionary for character-by-character reading (spelling.json) */
    SPELLING("spelling.json"),
    /** Emoji dictionary for emoji to text conversion (emoji.json) */
    EMOJI("emoji.json"),
    /**
     * Accent lexicon: word stress, length and tone in the notation of the
     * engine's built-in lexicon (accents.json). Its entries are words or
     * verbs, not replacements; see [DictionaryEntry.verb]. The engine loads
     * the file under the same name ([LaprdusStorage.ACCENT_LEXICON_FILE_NAME]).
     * The entries of a language's file (`accents_sl.json`) are of that
     * language; the engine refuses one that names another.
     */
    ACCENTS(LaprdusStorage.ACCENT_LEXICON_FILE_NAME);

    /**
     * The file of this type for one language ("hr", "sr", "bs", "sl" or "es"):
     * `user.json` and "sl" give `user_sl.json`. Null is the file for every
     * language, [fileName] itself. English has one set of files for its
     * three accents: "en", and "en_gb" too, give `user_en.json`.
     */
    fun fileName(language: String?): String =
        if (language == null) fileName
        else "${fileName.substringBeforeLast('.')}_${Language.dictionaryCode(language)}.${fileName.substringAfterLast('.')}"
}

/**
 * Represents a single entry in a user dictionary.
 */
data class DictionaryEntry(
    /** Unique identifier for this entry */
    val id: String = UUID.randomUUID().toString(),
    /** Original text to match */
    val grapheme: String,
    /** Replacement/pronunciation text */
    val phoneme: String,
    /** Whether matching is case-sensitive */
    val caseSensitive: Boolean = false,
    /** Whether to match whole words only */
    val wholeWord: Boolean = true,
    /** Optional comment explaining this entry */
    val comment: String = "",
    /**
     * Accent lexicon only: the entry (kept in [grapheme], with [phoneme]
     * empty) is a "verb" (`ur'e:d=i<p`, `dijel:i`) rather than a "word"
     * (`kontr'o:l*`, `sign'a:l|a|u|om`).
     */
    val verb: Boolean = false,
    /**
     * Accent lexicon only: "hr", "sr", "bs", "sl", "pl" or "es" limits the entry
     * to one language; "" is every language (in the file of one language: that
     * language).
     */
    val language: String = ""
)

/**
 * Repository for managing user dictionaries.
 * Handles loading, saving, and CRUD operations on dictionary entries.
 *
 * Dictionary files are stored in the app's device-protected files directory
 * (see [LaprdusStorage]) so the TTS service can apply them on the lock screen.
 * Files written by older versions into credential-encrypted storage are moved
 * by [DictionaryMigrator] before the first load or save; migration problems
 * are logged and reported through [storageError], never thrown.
 *
 * Writes are atomic (temp file + rename) because the TTS service reads
 * `user.json` on its synthesis thread while the UI edits it, and all
 * operations are serialized by a mutex.
 *
 * The repository edits one file at a time: the one of the type and language
 * last given to [loadDictionary] (a null language is the file for every
 * language, `user.json`; "sl" is `user_sl.json`).
 */
class DictionaryRepository internal constructor(
    private val dictionaryDir: File,
    private val migrator: LegacyMigrator? = null,
    private val logger: StorageLogger = StorageLogger.None,
    /** Finds the entries of a file that is not JSON; null leaves such a file unread. */
    private val entryTexts: ((String) -> List<String>)? = null,
) {
    companion object {
        private val _changes = MutableStateFlow(0L)

        /**
         * Counts the writes of user dictionary files in this process. The
         * speech service and the app's preview have their own engines and
         * reload the user dictionaries when it changes, so an edited entry
         * is heard right away.
         */
        val changes: StateFlow<Long> = _changes.asStateFlow()

        /** Production repository over device-protected storage with the shared migrator. */
        fun create(context: Context): DictionaryRepository = DictionaryRepository(
            dictionaryDir = LaprdusStorage.dictionaryDir(context),
            migrator = LaprdusStorage.dictionaryMigrator(context),
            logger = LaprdusStorage.logger("DictionaryRepository"),
            entryTexts = { LaprdusTTS.dictionaryEntries(it) }
        )
    }

    private val mutex = Mutex()

    private val _entries = MutableStateFlow<List<DictionaryEntry>>(emptyList())

    /** Flow of current dictionary entries */
    val entries: Flow<List<DictionaryEntry>> = _entries.asStateFlow()

    private val _storageError = MutableStateFlow<String?>(null)

    /** Human-readable description of the last storage/migration failure, or null. */
    val storageError: StateFlow<String?> = _storageError.asStateFlow()

    /** Result of the most recent migration attempt (diagnostics and tests). */
    @Volatile
    var lastMigrationResult: MigrationResult? = null
        private set

    @Volatile
    private var currentType: DictionaryType = DictionaryType.MAIN

    /** The language of the file being edited, or null for the file for every language. */
    @Volatile
    private var currentLanguage: String? = null

    /**
     * Why the file being edited could not be read, or null. It is not written
     * then: the list does not have what is in it (ISSUES.md I-294).
     */
    @Volatile
    private var unreadable: Exception? = null

    /**
     * Get the file for a dictionary type, for every language (null) or for
     * one language.
     */
    internal fun getDictionaryFile(type: DictionaryType, language: String? = null): File =
        File(dictionaryDir, type.fileName(language))

    /**
     * Runs the legacy-storage migration if it is still pending. Never throws
     * (except for simulated crashes in debug/test builds).
     */
    internal suspend fun ensureMigrated(): MigrationResult? {
        val migrator = migrator ?: return null
        return try {
            val result = migrator.migrateIfNeeded()
            if (result is MigrationResult.Migrated) _storageError.value = null
            if (result is MigrationResult.Migrated && result.itemCount > 0) _changes.update { it + 1 }
            lastMigrationResult = result
            result
        } catch (e: SimulatedMigrationCrashException) {
            throw e
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            logger.error("Dictionary migration failed; continuing with current dictionaries", e)
            _storageError.value = e.message ?: e.javaClass.simpleName
            MigrationResult.RetryLater(e).also { lastMigrationResult = it }
        }
    }

    /**
     * Load a dictionary from file; later saves and deletions go to the same
     * file.
     * @param type The type of dictionary to load
     * @param language "hr", "sr", "bs", "sl" or "es" for the file of that language
     *   (`user_sl.json`), null for the file for every language (`user.json`)
     * @return Result containing the list of entries or an error
     */
    suspend fun loadDictionary(type: DictionaryType, language: String? = null): Result<List<DictionaryEntry>> =
        withContext(Dispatchers.IO) {
            mutex.withLock {
                if (language != null && language !in Language.DICTIONARIES) {
                    return@withLock Result.failure(IllegalArgumentException("Unknown language: $language"))
                }
                currentType = type
                currentLanguage = language
                unreadable = null
                ensureMigrated()
                val file = getDictionaryFile(type, language)

                if (!file.exists()) {
                    _entries.value = emptyList()
                    return@withLock Result.success(emptyList())
                }

                try {
                    // Throws for a file saved in another encoding, whose č would be saved as U+FFFD
                    val json = Charsets.UTF_8.newDecoder().decode(ByteBuffer.wrap(file.readBytes())).toString()
                    val entries = try {
                        DictionaryJson.parse(json, type)
                    } catch (e: JSONException) {
                        DictionaryJson.parseEach(entryTexts?.invoke(json) ?: throw e, type)
                            .ifEmpty { if (json.isBlank()) emptyList() else throw e }
                    }
                    _entries.value = entries
                    Result.success(entries)
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    logger.warn("Failed to load dictionary ${file.name}", e)
                    _entries.value = emptyList()
                    unreadable = e
                    Result.failure(e)
                }
            }
        }

    /**
     * Save an entry to the current dictionary.
     * If the entry already exists (by ID), it will be updated.
     * Otherwise, it will be added.
     * @param entry The entry to save
     * @return Result indicating success or failure
     */
    suspend fun saveEntry(entry: DictionaryEntry): Result<Unit> = withContext(Dispatchers.IO) {
        mutex.withLock {
            try {
                ensureMigrated()
                unreadable?.let { throw it }
                val current = _entries.value.toMutableList()
                val existingIndex = current.indexOfFirst { it.id == entry.id }

                if (existingIndex >= 0) {
                    current[existingIndex] = entry
                } else {
                    current.add(entry)
                }

                saveDictionary(currentType, currentLanguage, current)
                _entries.value = current
                Result.success(Unit)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                logger.error("Failed to save dictionary entry", e)
                Result.failure(e)
            }
        }
    }

    /**
     * Delete an entry from the current dictionary.
     * @param entryId The ID of the entry to delete
     * @return Result indicating success or failure
     */
    suspend fun deleteEntry(entryId: String): Result<Unit> = withContext(Dispatchers.IO) {
        mutex.withLock {
            try {
                ensureMigrated()
                unreadable?.let { throw it }
                val current = _entries.value.filterNot { it.id == entryId }
                saveDictionary(currentType, currentLanguage, current)
                _entries.value = current
                Result.success(Unit)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                logger.error("Failed to delete dictionary entry", e)
                Result.failure(e)
            }
        }
    }

    /**
     * Get the current dictionary type.
     */
    fun getCurrentType(): DictionaryType = currentType

    /**
     * The language of the current dictionary file ("hr", "sr", "bs" or
     * "sl"), or null for the file for every language.
     */
    fun getCurrentLanguage(): String? = currentLanguage

    /**
     * Save dictionary entries to file atomically.
     */
    private fun saveDictionary(type: DictionaryType, language: String?, entries: List<DictionaryEntry>) {
        AtomicFiles.writeTextAtomically(getDictionaryFile(type, language), DictionaryJson.generate(entries, type))
        _changes.update { it + 1 }
    }
}
