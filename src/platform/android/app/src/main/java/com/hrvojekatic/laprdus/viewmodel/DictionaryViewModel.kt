package com.hrvojekatic.laprdus.viewmodel

import android.content.Context
import androidx.lifecycle.SavedStateHandle
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.hrvojekatic.laprdus.R
import com.hrvojekatic.laprdus.data.DictionaryEntry
import com.hrvojekatic.laprdus.data.DictionaryRepository
import com.hrvojekatic.laprdus.data.DictionaryType
import dagger.hilt.android.lifecycle.HiltViewModel
import dagger.hilt.android.qualifiers.ApplicationContext
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import java.util.UUID
import javax.inject.Inject

/** What the user has just done to an entry of the dictionary shown. */
enum class DictionaryAction { ADDED, SAVED, DUPLICATED, DELETED }

/**
 * An action that succeeded and is to be confirmed to the user in a short
 * message (a snackbar on the list screen, which TalkBack announces). [id]
 * tells two actions of the same kind apart, so that each gets its message.
 */
data class DictionaryNotice(val action: DictionaryAction, val id: Long)

/**
 * UI state for the dictionary management screens.
 */
data class DictionaryUiState(
    /** Whether data is currently loading */
    val isLoading: Boolean = true,
    /** List of entries in the current dictionary */
    val entries: List<DictionaryEntry> = emptyList(),
    /** Currently selected dictionary type */
    val selectedType: DictionaryType = DictionaryType.MAIN,
    /**
     * The language of the dictionary file shown ("hr", "sr", "bs", "sl" or "es"),
     * or null for the file for every language
     */
    val selectedLanguage: String? = null,
    /** Entry currently being edited (null for new entry) */
    val editingEntry: DictionaryEntry? = null,
    /** Error message to display */
    val error: String? = null,
    /** The last action that succeeded and has not been confirmed to the user yet */
    val notice: DictionaryNotice? = null
)

/**
 * ViewModel for dictionary management screens.
 * Handles loading, saving, and manipulating dictionary entries.
 *
 * [savedState] keeps which file is shown and which of its entries is open. The
 * system may end the process while the user is in another app, and brings the
 * screens back later, the edit screen with the text typed in it: until
 * 2026-12-29 that was then a new entry of the main dictionary, whatever had
 * been open (ISSUES.md I-293).
 */
@HiltViewModel
class DictionaryViewModel @Inject constructor(
    @param:ApplicationContext private val context: Context,
    private val repository: DictionaryRepository,
    private val savedState: SavedStateHandle
) : ViewModel() {

    private companion object {
        const val TYPE = "dictionary_type"
        const val LANGUAGE = "dictionary_language"
        /** The place of the open entry in the file: ids are made anew when a file is read. */
        const val OPEN_ENTRY = "dictionary_open_entry"
    }

    private val _uiState = MutableStateFlow(DictionaryUiState())
    val uiState: StateFlow<DictionaryUiState> = _uiState.asStateFlow()

    /** The id of the last [DictionaryNotice]. */
    private var lastNoticeId = 0L

    init {
        val type = DictionaryType.entries.find { it.name == savedState.get<String>(TYPE) }
        load(type ?: DictionaryType.MAIN, savedState[LANGUAGE], savedState[OPEN_ENTRY])
        observeEntries()
        observeStorageErrors()
    }

    /**
     * Surface a failed migration of dictionaries saved by an older version
     * (the repository logs the technical details).
     */
    private fun observeStorageErrors() {
        viewModelScope.launch {
            repository.storageError.collect { message ->
                if (message != null) {
                    _uiState.update { it.copy(error = context.getString(R.string.error_dictionary_migration)) }
                }
            }
        }
    }

    /**
     * Observe changes to the repository's entries.
     */
    private fun observeEntries() {
        viewModelScope.launch {
            repository.entries.collect { entries ->
                _uiState.update { it.copy(entries = entries, isLoading = false) }
            }
        }
    }

    /**
     * Load a dictionary by type, in the language selected.
     * @param type The type of dictionary to load
     * @param language The language of its file, null for every language
     */
    fun loadDictionary(type: DictionaryType, language: String? = _uiState.value.selectedLanguage) =
        load(type, language, openEntry = null)

    /** [openEntry]: the entry that was open when the process ended, by its place. */
    private fun load(type: DictionaryType, language: String?, openEntry: Int?) {
        savedState[TYPE] = type.name
        savedState[LANGUAGE] = language
        savedState[OPEN_ENTRY] = openEntry
        _uiState.update {
            it.copy(isLoading = true, selectedType = type, selectedLanguage = language, editingEntry = null)
        }
        viewModelScope.launch {
            repository.loadDictionary(type, language)
                .onSuccess { entries ->
                    _uiState.update {
                        // (another entry may have been opened while the file was read)
                        val place = openEntry?.takeIf { savedState.get<Int>(OPEN_ENTRY) == openEntry }
                        val open = place?.let(entries::getOrNull) ?: it.editingEntry
                        it.copy(entries = entries, isLoading = false, editingEntry = open)
                    }
                }
                .onFailure { e ->
                    _uiState.update { it.copy(error = e.message, isLoading = false) }
                }
        }
    }

    /**
     * Show the file of one language ("hr", "sr", "bs", "sl" or "es") of the
     * selected type, or with null the file for every language.
     */
    fun selectLanguage(language: String?) {
        loadDictionary(_uiState.value.selectedType, language)
    }

    /**
     * Save an entry to the current dictionary: a new one is added, one the
     * dictionary has (by its id) is changed. The user is told which.
     * @param entry The entry to save
     */
    fun saveEntry(entry: DictionaryEntry) {
        val known = _uiState.value.entries.any { it.id == entry.id }
        save(entry, if (known) DictionaryAction.SAVED else DictionaryAction.ADDED)
    }

    private fun save(entry: DictionaryEntry, action: DictionaryAction) {
        viewModelScope.launch {
            repository.saveEntry(entry)
                .onSuccess { confirm(action) }
                .onFailure { e ->
                    _uiState.update { it.copy(error = e.message) }
                }
        }
    }

    /**
     * Delete an entry from the current dictionary.
     * @param entryId The ID of the entry to delete
     */
    fun deleteEntry(entryId: String) {
        viewModelScope.launch {
            repository.deleteEntry(entryId)
                .onSuccess { confirm(DictionaryAction.DELETED) }
                .onFailure { e ->
                    _uiState.update { it.copy(error = e.message) }
                }
        }
    }

    /** Only an action that succeeded is confirmed; a failed one shows its error. */
    private fun confirm(action: DictionaryAction) {
        val notice = DictionaryNotice(action, ++lastNoticeId)
        _uiState.update { it.copy(notice = notice) }
    }

    /**
     * The screen has shown the notice with this id. A newer one, of an
     * action finished in the meantime, stays to be shown.
     */
    fun noticeShown(id: Long) {
        _uiState.update { if (it.notice?.id == id) it.copy(notice = null) else it }
    }

    /**
     * Duplicate an entry.
     * Creates a copy of the entry with a new ID and modified grapheme. An
     * accent lexicon entry is copied as it is: " (copy)" would make it a
     * different, unaccented word.
     * @param entry The entry to duplicate
     */
    fun duplicateEntry(entry: DictionaryEntry) {
        val accents = _uiState.value.selectedType == DictionaryType.ACCENTS
        val duplicate = entry.copy(
            id = UUID.randomUUID().toString(),
            grapheme = if (accents) entry.grapheme else entry.grapheme + " (copy)"
        )
        save(duplicate, DictionaryAction.DUPLICATED)
    }

    /**
     * Set the entry being edited. The user has gone on to another entry, so
     * the notice of the last action is over: the list screen, which the edit
     * screen replaces, could not report it shown and would show it again.
     * @param entry The entry to edit, or null for a new entry
     */
    fun setEditingEntry(entry: DictionaryEntry?) {
        savedState[OPEN_ENTRY] = _uiState.value.entries.indexOfFirst { it.id == entry?.id }.takeIf { it >= 0 }
        _uiState.update { it.copy(editingEntry = entry, notice = null) }
    }

    /**
     * Clear any error message.
     */
    fun clearError() {
        _uiState.update { it.copy(error = null) }
    }
}
