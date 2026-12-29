package com.hrvojekatic.laprdus.data

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.hrvojekatic.laprdus.tts.LaprdusTTS
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File

/**
 * A dictionary file with the slips of a hand edit, listed by the editor through
 * the engine's own scanner in the native library (ISSUES.md I-294). It works in
 * a folder of its own: the user's dictionaries are left alone.
 */
@RunWith(AndroidJUnit4::class)
class DictionaryEntriesInstrumentedTest {

    private val cache = InstrumentationRegistry.getInstrumentation().targetContext.cacheDir

    @Test
    fun aFileThatIsNotJsonIsListedAndKept() = runBlocking {
        val folder = File(cache, "dictionary-entries").apply { deleteRecursively(); mkdirs() }
        val file = File(folder, DictionaryType.SPELLING.fileName)
        val repository = DictionaryRepository(folder, entryTexts = { LaprdusTTS.dictionaryEntries(it) })
        file.writeText(
            """
            {"entries": [
                {"character": "}", "pronunciation": "desna vitica"}   // no comma
                {"character": "č", "pronunciation": "če",},
                {"character": "😀" "pronunciation": "smajli"}
            ]}
            """.trimIndent()
        )

        val listed = repository.loadDictionary(DictionaryType.SPELLING).getOrThrow()
        repository.saveEntry(DictionaryEntry(grapheme = "x", phoneme = "iks")).getOrThrow()

        val entries = listOf("}" to "desna vitica", "č" to "če", "😀" to "smajli")
        assertEquals(entries, listed.map { it.grapheme to it.phoneme })
        val saved = DictionaryJson.parse(file.readText(), DictionaryType.SPELLING)
        assertEquals(entries + ("x" to "iks"), saved.map { it.grapheme to it.phoneme })
        folder.deleteRecursively()
        Unit
    }
}
