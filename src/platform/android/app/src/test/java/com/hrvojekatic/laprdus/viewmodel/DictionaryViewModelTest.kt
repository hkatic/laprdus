package com.hrvojekatic.laprdus.viewmodel

import com.hrvojekatic.laprdus.data.DictionaryEntry
import com.hrvojekatic.laprdus.data.DictionaryRepository
import com.hrvojekatic.laprdus.data.DictionaryType
import android.content.Context
import androidx.lifecycle.SavedStateHandle
import io.mockk.coEvery
import io.mockk.every
import io.mockk.coVerify
import io.mockk.mockk
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

/**
 * Unit tests for DictionaryViewModel.
 * Tests cover state management, CRUD operations, and error handling.
 */
@OptIn(ExperimentalCoroutinesApi::class)
class DictionaryViewModelTest {

    private val testDispatcher = StandardTestDispatcher()
    private lateinit var mockContext: Context
    private lateinit var mockRepository: DictionaryRepository
    private lateinit var viewModel: DictionaryViewModel

    @Before
    fun setup() {
        Dispatchers.setMain(testDispatcher)
        mockRepository = mockk(relaxed = true)
        every { mockRepository.storageError } returns MutableStateFlow(null)
        mockContext = mockk(relaxed = true)
    }

    @After
    fun cleanup() {
        Dispatchers.resetMain()
    }

    // ==========================================================================
    // Initial State Tests
    // ==========================================================================

    @Test
    fun `initial state has correct defaults`() = runTest {
        coEvery { mockRepository.loadDictionary(any()) } returns Result.success(emptyList())
        viewModel = DictionaryViewModel(mockContext, mockRepository, SavedStateHandle())
        advanceUntilIdle()

        val state = viewModel.uiState.value

        assertFalse(state.isLoading)
        assertEquals(DictionaryType.MAIN, state.selectedType)
        assertTrue(state.entries.isEmpty())
        assertNull(state.editingEntry)
        assertNull(state.error)
    }

    // ==========================================================================
    // Load Dictionary Tests
    // ==========================================================================

    @Test
    fun `loadDictionary updates entries on success`() = runTest {
        val testEntries = listOf(
            DictionaryEntry(id = "1", grapheme = "test", phoneme = "tst"),
            DictionaryEntry(id = "2", grapheme = "hello", phoneme = "helo")
        )
        coEvery { mockRepository.loadDictionary(DictionaryType.MAIN) } returns Result.success(testEntries)

        viewModel = DictionaryViewModel(mockContext, mockRepository, SavedStateHandle())
        advanceUntilIdle()

        val state = viewModel.uiState.value
        assertEquals(2, state.entries.size)
        assertEquals("test", state.entries[0].grapheme)
    }

    @Test
    fun `loadDictionary sets error on failure`() = runTest {
        coEvery { mockRepository.loadDictionary(any()) } returns Result.failure(Exception("Load failed"))

        viewModel = DictionaryViewModel(mockContext, mockRepository, SavedStateHandle())
        advanceUntilIdle()

        val state = viewModel.uiState.value
        assertTrue(state.entries.isEmpty())
        // Error should be set
        assertEquals("Load failed", state.error)
    }

    @Test
    fun `loadDictionary changes type correctly`() = runTest {
        coEvery { mockRepository.loadDictionary(DictionaryType.MAIN) } returns Result.success(emptyList())
        coEvery { mockRepository.loadDictionary(DictionaryType.SPELLING) } returns Result.success(
            listOf(DictionaryEntry(id = "spell-1", grapheme = "A", phoneme = "a"))
        )

        viewModel = DictionaryViewModel(mockContext, mockRepository, SavedStateHandle())
        advanceUntilIdle()

        viewModel.loadDictionary(DictionaryType.SPELLING)
        advanceUntilIdle()

        val state = viewModel.uiState.value
        assertEquals(DictionaryType.SPELLING, state.selectedType)
        assertEquals(1, state.entries.size)
    }

    // ==========================================================================
    // Language Tests (a dictionary for every language or for one)
    // ==========================================================================

    @Test
    fun `the dictionary for every language is shown first`() = runTest {
        coEvery { mockRepository.loadDictionary(any(), any()) } returns Result.success(emptyList())
        viewModel = DictionaryViewModel(mockContext, mockRepository, SavedStateHandle())
        advanceUntilIdle()

        assertNull(viewModel.uiState.value.selectedLanguage)
        coVerify { mockRepository.loadDictionary(DictionaryType.MAIN, null) }
    }

    @Test
    fun `selectLanguage loads the file of that language of the type shown`() = runTest {
        coEvery { mockRepository.loadDictionary(any(), any()) } returns Result.success(emptyList())
        coEvery { mockRepository.loadDictionary(DictionaryType.EMOJI, "sl") } returns Result.success(
            listOf(DictionaryEntry(id = "sl-1", grapheme = "😀", phoneme = "nasmeh"))
        )
        viewModel = DictionaryViewModel(mockContext, mockRepository, SavedStateHandle())
        advanceUntilIdle()
        viewModel.loadDictionary(DictionaryType.EMOJI)
        advanceUntilIdle()

        viewModel.selectLanguage("sl")
        advanceUntilIdle()

        val state = viewModel.uiState.value
        assertEquals(DictionaryType.EMOJI, state.selectedType)
        assertEquals("sl", state.selectedLanguage)
        assertEquals(listOf("nasmeh"), state.entries.map { it.phoneme })
        coVerify { mockRepository.loadDictionary(DictionaryType.EMOJI, "sl") }
    }

    @Test
    fun `a new type keeps the language selected`() = runTest {
        coEvery { mockRepository.loadDictionary(any(), any()) } returns Result.success(emptyList())
        viewModel = DictionaryViewModel(mockContext, mockRepository, SavedStateHandle())
        advanceUntilIdle()
        viewModel.selectLanguage("hr")
        advanceUntilIdle()

        viewModel.loadDictionary(DictionaryType.ACCENTS)
        advanceUntilIdle()

        assertEquals("hr", viewModel.uiState.value.selectedLanguage)
        coVerify { mockRepository.loadDictionary(DictionaryType.ACCENTS, "hr") }
    }

    @Test
    fun `selecting every language again loads the file for every language`() = runTest {
        coEvery { mockRepository.loadDictionary(any(), any()) } returns Result.success(emptyList())
        viewModel = DictionaryViewModel(mockContext, mockRepository, SavedStateHandle())
        advanceUntilIdle()
        viewModel.loadDictionary(DictionaryType.SPELLING)
        viewModel.selectLanguage("sr")
        advanceUntilIdle()

        viewModel.selectLanguage(null)
        advanceUntilIdle()

        assertNull(viewModel.uiState.value.selectedLanguage)
        coVerify { mockRepository.loadDictionary(DictionaryType.SPELLING, "sr") }
        coVerify(exactly = 2) { mockRepository.loadDictionary(DictionaryType.SPELLING, null) }
    }

    // ==========================================================================
    // Save Entry Tests
    // ==========================================================================

    @Test
    fun `saveEntry adds new entry to state`() = runTest {
        coEvery { mockRepository.loadDictionary(any()) } returns Result.success(emptyList())
        coEvery { mockRepository.saveEntry(any()) } returns Result.success(Unit)

        viewModel = DictionaryViewModel(mockContext, mockRepository, SavedStateHandle())
        advanceUntilIdle()

        val newEntry = DictionaryEntry(
            id = "new-1",
            grapheme = "new",
            phoneme = "nju"
        )
        viewModel.saveEntry(newEntry)
        advanceUntilIdle()

        coVerify { mockRepository.saveEntry(newEntry) }
    }

    @Test
    fun `saveEntry updates existing entry in state`() = runTest {
        val existingEntry = DictionaryEntry(id = "exist-1", grapheme = "old", phoneme = "old")
        coEvery { mockRepository.loadDictionary(any()) } returns Result.success(listOf(existingEntry))
        coEvery { mockRepository.saveEntry(any()) } returns Result.success(Unit)

        viewModel = DictionaryViewModel(mockContext, mockRepository, SavedStateHandle())
        advanceUntilIdle()

        val updatedEntry = existingEntry.copy(phoneme = "new")
        viewModel.saveEntry(updatedEntry)
        advanceUntilIdle()

        coVerify { mockRepository.saveEntry(updatedEntry) }
    }

    // ==========================================================================
    // Delete Entry Tests
    // ==========================================================================

    @Test
    fun `deleteEntry removes entry from state`() = runTest {
        val entry = DictionaryEntry(id = "del-1", grapheme = "delete", phoneme = "del")
        coEvery { mockRepository.loadDictionary(any()) } returns Result.success(listOf(entry))
        coEvery { mockRepository.deleteEntry(any()) } returns Result.success(Unit)

        viewModel = DictionaryViewModel(mockContext, mockRepository, SavedStateHandle())
        advanceUntilIdle()

        viewModel.deleteEntry("del-1")
        advanceUntilIdle()

        coVerify { mockRepository.deleteEntry("del-1") }
    }

    // ==========================================================================
    // Duplicate Entry Tests
    // ==========================================================================

    @Test
    fun `duplicateEntry creates copy with modified grapheme`() = runTest {
        val original = DictionaryEntry(
            id = "orig-1",
            grapheme = "original",
            phoneme = "orig",
            comment = "test comment",
            caseSensitive = true,
            wholeWord = false
        )
        coEvery { mockRepository.loadDictionary(any()) } returns Result.success(listOf(original))
        coEvery { mockRepository.saveEntry(any()) } returns Result.success(Unit)

        viewModel = DictionaryViewModel(mockContext, mockRepository, SavedStateHandle())
        advanceUntilIdle()

        viewModel.duplicateEntry(original)
        advanceUntilIdle()

        // Should save a new entry with modified grapheme
        coVerify {
            mockRepository.saveEntry(
                match { entry ->
                    entry.grapheme.contains("original") &&
                    entry.grapheme.contains("(") &&
                    entry.phoneme == "orig" &&
                    entry.comment == "test comment" &&
                    entry.caseSensitive &&
                    !entry.wholeWord &&
                    entry.id != "orig-1"
                }
            )
        }
    }

    // ==========================================================================
    // Editing Entry State Tests
    // ==========================================================================

    @Test
    fun `setEditingEntry updates editing state`() = runTest {
        coEvery { mockRepository.loadDictionary(any()) } returns Result.success(emptyList())

        viewModel = DictionaryViewModel(mockContext, mockRepository, SavedStateHandle())
        advanceUntilIdle()

        val entry = DictionaryEntry(id = "edit-1", grapheme = "edit", phoneme = "edt")
        viewModel.setEditingEntry(entry)

        assertEquals(entry, viewModel.uiState.value.editingEntry)
    }

    @Test
    fun `setEditingEntry null clears editing state`() = runTest {
        coEvery { mockRepository.loadDictionary(any()) } returns Result.success(emptyList())

        viewModel = DictionaryViewModel(mockContext, mockRepository, SavedStateHandle())
        advanceUntilIdle()

        val entry = DictionaryEntry(id = "edit-1", grapheme = "edit", phoneme = "edt")
        viewModel.setEditingEntry(entry)
        viewModel.setEditingEntry(null)

        assertNull(viewModel.uiState.value.editingEntry)
    }

    // ==========================================================================
    // Error Handling Tests
    // ==========================================================================

    @Test
    fun `clearError removes error from state`() = runTest {
        coEvery { mockRepository.loadDictionary(any()) } returns Result.failure(Exception("Error"))

        viewModel = DictionaryViewModel(mockContext, mockRepository, SavedStateHandle())
        advanceUntilIdle()

        assertEquals("Error", viewModel.uiState.value.error)

        viewModel.clearError()

        assertNull(viewModel.uiState.value.error)
    }

    @Test
    fun `saveEntry error sets error state`() = runTest {
        coEvery { mockRepository.loadDictionary(any()) } returns Result.success(emptyList())
        coEvery { mockRepository.saveEntry(any()) } returns Result.failure(Exception("Save failed"))

        viewModel = DictionaryViewModel(mockContext, mockRepository, SavedStateHandle())
        advanceUntilIdle()

        val entry = DictionaryEntry(id = "err-1", grapheme = "error", phoneme = "err")
        viewModel.saveEntry(entry)
        advanceUntilIdle()

        assertEquals("Save failed", viewModel.uiState.value.error)
    }

    @Test
    fun `deleteEntry error sets error state`() = runTest {
        val entry = DictionaryEntry(id = "del-err-1", grapheme = "delete", phoneme = "del")
        coEvery { mockRepository.loadDictionary(any()) } returns Result.success(listOf(entry))
        coEvery { mockRepository.deleteEntry(any()) } returns Result.failure(Exception("Delete failed"))

        viewModel = DictionaryViewModel(mockContext, mockRepository, SavedStateHandle())
        advanceUntilIdle()

        viewModel.deleteEntry("del-err-1")
        advanceUntilIdle()

        assertEquals("Delete failed", viewModel.uiState.value.error)
    }

    // ==========================================================================
    // Notices: an action that succeeded is confirmed to the user
    // ==========================================================================

    private fun viewModelWith(vararg entries: DictionaryEntry): DictionaryViewModel {
        coEvery { mockRepository.loadDictionary(any()) } returns Result.success(entries.toList())
        coEvery { mockRepository.saveEntry(any()) } returns Result.success(Unit)
        coEvery { mockRepository.deleteEntry(any()) } returns Result.success(Unit)
        return DictionaryViewModel(mockContext, mockRepository, SavedStateHandle())
    }

    @Test
    fun `no notice before any action`() = runTest {
        viewModel = viewModelWith()
        advanceUntilIdle()

        assertNull(viewModel.uiState.value.notice)
    }

    @Test
    fun `saving a new entry is confirmed as added`() = runTest {
        viewModel = viewModelWith()
        advanceUntilIdle()

        viewModel.saveEntry(DictionaryEntry(id = "new-1", grapheme = "new", phoneme = "nju"))
        advanceUntilIdle()

        assertEquals(DictionaryAction.ADDED, viewModel.uiState.value.notice?.action)
    }

    @Test
    fun `saving an entry the dictionary has is confirmed as saved`() = runTest {
        val existing = DictionaryEntry(id = "exist-1", grapheme = "old", phoneme = "old")
        viewModel = viewModelWith(existing)
        advanceUntilIdle()

        viewModel.saveEntry(existing.copy(phoneme = "new"))
        advanceUntilIdle()

        assertEquals(DictionaryAction.SAVED, viewModel.uiState.value.notice?.action)
    }

    @Test
    fun `duplicating and deleting are confirmed as such`() = runTest {
        val entry = DictionaryEntry(id = "e-1", grapheme = "word", phoneme = "vord")
        viewModel = viewModelWith(entry)
        advanceUntilIdle()

        viewModel.duplicateEntry(entry)
        advanceUntilIdle()
        assertEquals(DictionaryAction.DUPLICATED, viewModel.uiState.value.notice?.action)

        viewModel.deleteEntry("e-1")
        advanceUntilIdle()
        assertEquals(DictionaryAction.DELETED, viewModel.uiState.value.notice?.action)
    }

    @Test
    fun `a failed action is not confirmed`() = runTest {
        coEvery { mockRepository.loadDictionary(any()) } returns Result.success(emptyList())
        coEvery { mockRepository.saveEntry(any()) } returns Result.failure(Exception("Save failed"))
        coEvery { mockRepository.deleteEntry(any()) } returns Result.failure(Exception("Delete failed"))
        viewModel = DictionaryViewModel(mockContext, mockRepository, SavedStateHandle())
        advanceUntilIdle()

        viewModel.saveEntry(DictionaryEntry(id = "err-1", grapheme = "error", phoneme = "err"))
        viewModel.deleteEntry("err-1")
        advanceUntilIdle()

        assertNull(viewModel.uiState.value.notice)
    }

    @Test
    fun `two actions of the same kind are two notices`() = runTest {
        viewModel = viewModelWith()
        advanceUntilIdle()

        viewModel.deleteEntry("a")
        advanceUntilIdle()
        val first = viewModel.uiState.value.notice
        viewModel.deleteEntry("b")
        advanceUntilIdle()
        val second = viewModel.uiState.value.notice

        assertEquals(DictionaryAction.DELETED, first?.action)
        assertEquals(DictionaryAction.DELETED, second?.action)
        assertTrue("each notice has an id of its own", first?.id != second?.id)
    }

    @Test
    fun `a shown notice is cleared and a newer one is kept`() = runTest {
        viewModel = viewModelWith()
        advanceUntilIdle()

        viewModel.deleteEntry("a")
        advanceUntilIdle()
        val first = viewModel.uiState.value.notice!!
        viewModel.deleteEntry("b")
        advanceUntilIdle()
        val second = viewModel.uiState.value.notice!!

        // The screen reports the first one late: the second is still to be shown
        viewModel.noticeShown(first.id)
        assertEquals(second, viewModel.uiState.value.notice)

        viewModel.noticeShown(second.id)
        assertNull(viewModel.uiState.value.notice)
    }

    @Test
    fun `opening an entry ends the notice of the last action`() = runTest {
        val entry = DictionaryEntry(id = "a", grapheme = "test", phoneme = "tst")
        viewModel = viewModelWith(entry)
        advanceUntilIdle()

        // The list screen is replaced while its message is on screen and
        // cannot report it shown: back on the list it must not come again
        viewModel.deleteEntry("b")
        advanceUntilIdle()
        viewModel.setEditingEntry(entry)
        assertNull(viewModel.uiState.value.notice)

        viewModel.deleteEntry("c")
        advanceUntilIdle()
        viewModel.setEditingEntry(null)
        assertNull(viewModel.uiState.value.notice)
    }

    @Test
    fun `an action on the entry opened is confirmed`() = runTest {
        val entry = DictionaryEntry(id = "a", grapheme = "test", phoneme = "tst")
        viewModel = viewModelWith(entry)
        advanceUntilIdle()

        viewModel.setEditingEntry(entry)
        viewModel.saveEntry(entry.copy(phoneme = "test"))
        advanceUntilIdle()

        assertEquals(DictionaryAction.SAVED, viewModel.uiState.value.notice?.action)
    }

    // ==========================================================================
    // The process ended in the background (ISSUES.md I-293)
    // ==========================================================================

    @Test
    fun `the file and the open entry come back after the process has ended`() = runTest {
        // A file that is read again has new ids: the entry is known by its place
        fun read() = listOf(
            DictionaryEntry(grapheme = ".", phoneme = "pika"),
            DictionaryEntry(grapheme = "@", phoneme = "afna")
        )
        coEvery { mockRepository.loadDictionary(any(), any()) } returnsMany List(4) { Result.success(read()) }
        val saved = SavedStateHandle()
        viewModel = DictionaryViewModel(mockContext, mockRepository, saved)
        viewModel.loadDictionary(DictionaryType.SPELLING, "sl")
        advanceUntilIdle()
        viewModel.setEditingEntry(viewModel.uiState.value.entries[1])

        val state = DictionaryViewModel(mockContext, mockRepository, saved).also { advanceUntilIdle() }.uiState.value

        assertEquals(DictionaryType.SPELLING, state.selectedType)
        assertEquals("sl", state.selectedLanguage)
        assertEquals("@", state.editingEntry?.grapheme)
        assertEquals(state.entries[1].id, state.editingEntry?.id)
        coVerify { mockRepository.loadDictionary(DictionaryType.SPELLING, "sl") }
    }

    @Test
    fun `no entry is open in another file`() = runTest {
        val entry = DictionaryEntry(id = "a", grapheme = "test", phoneme = "tst")
        coEvery { mockRepository.loadDictionary(any(), any()) } returns Result.success(listOf(entry))
        val saved = SavedStateHandle()
        viewModel = DictionaryViewModel(mockContext, mockRepository, saved)
        advanceUntilIdle()
        viewModel.setEditingEntry(entry)
        viewModel.selectLanguage("hr")
        advanceUntilIdle()

        val state = DictionaryViewModel(mockContext, mockRepository, saved).also { advanceUntilIdle() }.uiState.value

        assertEquals("hr", state.selectedLanguage)
        assertNull(state.editingEntry)
    }
}
