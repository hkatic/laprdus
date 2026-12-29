package com.hrvojekatic.laprdus.data

import org.json.JSONArray
import org.json.JSONException
import org.json.JSONObject
import org.json.JSONTokener

/**
 * JSON (de)serialization of user dictionaries, for [DictionaryRepository]
 * (editing). The engine reads the same files itself (every kind and
 * language, `user.json` and `user_sl.json`), in the same format.
 *
 * Format (same as Android and Apple user dictionaries):
 * `{"version":"1.0","entries":[{"grapheme":..,"phoneme":..,"caseSensitive":..,"wholeWord":..,"comment":..}]}`
 *
 * The accent lexicon ([DictionaryType.ACCENTS]) has entries of its own, read
 * by the engine itself: `{"word":"kontr'o:l*"}` or `{"verb":"ur'e:d=i<p"}`,
 * with an optional `"language"` ("hr", "sr", "bs", "sl", "pl") and `"comment"`. The
 * entry's text is kept in [DictionaryEntry.grapheme].
 *
 * A spelling entry may also be written with `character` and `pronunciation`, as
 * the manual shows it, and an emoji entry with `emoji` and `text`: the engine
 * reads both. Until 2026-12-29 the editor listed nothing of such a file, and the
 * next save emptied it (ISSUES.md I-294, as I-70 in the Configurator).
 */
internal object DictionaryJson {
    const val VERSION = "1.0"

    /**
     * The keys of an entry's two texts, in the order the engine tries them:
     * `Kind::entry_keys()` in `src/common/dictionary/mod.rs`, change the two
     * together.
     */
    private fun entryKeys(type: DictionaryType): Pair<List<String>, List<String>> = when (type) {
        DictionaryType.MAIN -> listOf("grapheme") to listOf("phoneme")
        DictionaryType.SPELLING -> listOf("character", "grapheme") to listOf("pronunciation", "phoneme")
        DictionaryType.EMOJI -> listOf("emoji", "grapheme") to listOf("text", "phoneme")
        DictionaryType.ACCENTS -> emptyList<String>() to emptyList()
    }

    /**
     * A field of an entry that is no JSON object, whatever stands around it:
     * looked for at every place, as a text without its closing quote ends at
     * the quote the next key begins with.
     */
    private val FIELD = Regex("""(?=("\w+"\s*:\s*(?:"[^"\\]*(?:\\.[^"\\]*)*"|true|false)))""")

    /**
     * Parses dictionary JSON. Entries without a grapheme (for the accent
     * lexicon: with neither a word nor a verb) are skipped. A hand-written
     * accent entry with both a word and a verb, which the engine rejects, is
     * listed as a word and a verb, so that saving keeps both halves (as two
     * entries the engine accepts).
     * @throws JSONException if the document is not valid dictionary JSON
     */
    @Throws(JSONException::class)
    fun parse(json: String, type: DictionaryType = DictionaryType.MAIN): List<DictionaryEntry> {
        val tokens = JSONTokener(json)
        val root = tokens.nextValue() as? JSONObject ?: throw tokens.syntaxError("No object")
        if (tokens.nextClean() != '\u0000') throw tokens.syntaxError("Text behind the object")
        val entriesArray = root.optJSONArray("entries") ?: return emptyList()
        return (0 until entriesArray.length()).mapNotNull(entriesArray::optJSONObject).flatMap { entries(it, type) }
    }

    /**
     * The entries of a file that is not JSON, from the text of each
     * ([com.hrvojekatic.laprdus.tts.LaprdusTTS.dictionaryEntries]). They are
     * read field by field, as in the Configurator: an entry with a slip in one
     * of its texts is listed as it stands, to be mended, and the next save keeps
     * it. One with the slip in a key is not listed, and the engine does not read
     * it either.
     */
    fun parseEach(texts: List<String>, type: DictionaryType): List<DictionaryEntry> = texts.flatMap { text ->
        val fields = FIELD.findAll(text).joinToString(",", "{", "}") { it.groupValues[1] }
        try {
            entries(JSONObject(fields), type)
        } catch (_: JSONException) {
            emptyList()
        }
    }

    private fun entries(entryObj: JSONObject, type: DictionaryType): List<DictionaryEntry> {
        val comment = entryObj.optString("comment", "")
        if (type == DictionaryType.ACCENTS) {
            val language = entryObj.optString("language", "")
            return listOf("word", "verb").mapNotNull { key ->
                val text = entryObj.optString(key, "")
                if (text.isEmpty()) null
                else DictionaryEntry(
                    grapheme = text, phoneme = "", verb = key == "verb", language = language, comment = comment
                )
            }
        }
        val (matched, replacements) = entryKeys(type)
        fun first(keys: List<String>): String =
            keys.firstNotNullOfOrNull { key -> (entryObj.opt(key) as? String)?.ifEmpty { null } }.orEmpty()
        val grapheme = first(matched)
        if (grapheme.isEmpty()) return emptyList()
        return listOf(
            DictionaryEntry(
                grapheme = grapheme,
                phoneme = first(replacements),
                caseSensitive = entryObj.optBoolean("caseSensitive", false),
                wholeWord = entryObj.optBoolean("wholeWord", true),
                comment = comment
            )
        )
    }

    fun generate(entries: List<DictionaryEntry>, type: DictionaryType = DictionaryType.MAIN): String {
        val root = JSONObject()
        root.put("version", VERSION)
        val entriesArray = JSONArray()
        entries.forEach { entry ->
            entriesArray.put(if (type == DictionaryType.ACCENTS) accentObject(entry) else entryObject(entry))
        }
        root.put("entries", entriesArray)
        return root.toString(4)
    }

    /** One accent lexicon entry as the engine reads it; also what [checkAccentEntry] checks. */
    fun accentObject(entry: DictionaryEntry): JSONObject {
        val entryObj = JSONObject()
        entryObj.put(if (entry.verb) "verb" else "word", entry.grapheme)
        if (entry.language.isNotEmpty()) {
            entryObj.put("language", entry.language)
        }
        if (entry.comment.isNotEmpty()) {
            entryObj.put("comment", entry.comment)
        }
        return entryObj
    }

    private fun entryObject(entry: DictionaryEntry): JSONObject {
        val entryObj = JSONObject()
        entryObj.put("grapheme", entry.grapheme)
        entryObj.put("phoneme", entry.phoneme)
        entryObj.put("caseSensitive", entry.caseSensitive)
        entryObj.put("wholeWord", entry.wholeWord)
        if (entry.comment.isNotEmpty()) {
            entryObj.put("comment", entry.comment)
        }
        return entryObj
    }

    /** A one-entry accent lexicon, for the engine's check before an entry is saved. */
    fun accentLexiconOf(entry: DictionaryEntry): String {
        val root = JSONObject()
        root.put("entries", JSONArray().put(accentObject(entry)))
        return root.toString()
    }
}
