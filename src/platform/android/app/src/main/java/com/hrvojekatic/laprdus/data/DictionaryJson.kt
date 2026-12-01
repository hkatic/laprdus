package com.hrvojekatic.laprdus.data

import org.json.JSONArray
import org.json.JSONException
import org.json.JSONObject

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
 */
internal object DictionaryJson {
    const val VERSION = "1.0"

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
        val root = JSONObject(json)
        val entriesArray = root.optJSONArray("entries") ?: return emptyList()
        val entries = ArrayList<DictionaryEntry>(entriesArray.length())
        for (i in 0 until entriesArray.length()) {
            val entryObj = entriesArray.optJSONObject(i) ?: continue
            if (type == DictionaryType.ACCENTS) {
                val language = entryObj.optString("language", "")
                val comment = entryObj.optString("comment", "")
                val word = entryObj.optString("word", "")
                if (word.isNotEmpty()) {
                    entries.add(DictionaryEntry(grapheme = word, phoneme = "", language = language, comment = comment))
                }
                val verb = entryObj.optString("verb", "")
                if (verb.isNotEmpty()) {
                    entries.add(
                        DictionaryEntry(grapheme = verb, phoneme = "", verb = true, language = language, comment = comment)
                    )
                }
                continue
            }
            val grapheme = entryObj.optString("grapheme", "")
            if (grapheme.isEmpty()) continue
            entries.add(
                DictionaryEntry(
                    grapheme = grapheme,
                    phoneme = entryObj.optString("phoneme", ""),
                    caseSensitive = entryObj.optBoolean("caseSensitive", false),
                    wholeWord = entryObj.optBoolean("wholeWord", true),
                    comment = entryObj.optString("comment", "")
                )
            )
        }
        return entries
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
