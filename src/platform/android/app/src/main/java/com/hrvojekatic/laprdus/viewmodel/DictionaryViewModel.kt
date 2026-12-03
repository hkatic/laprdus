package com.hrvojekatic.laprdus.viewmodel

import android.content.Context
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
    val error: String? = null
)

/**
 * ViewModel for dictionary management screens.
 * Handles loading, saving, and manipulating dictionary entries.
 */
@HiltViewModel
class DictionaryViewModel @Inject constructor(
    @param:ApplicationContext private val context: Context,
    private val repository: DictionaryRepository
) : ViewModel() {

    private val _uiState = MutableStateFlow(DictionaryUiState())
    val uiState: StateFlow<DictionaryUiState> = _uiState.asStateFlow()

    init {
        loadDictionary(DictionaryType.MAIN, null)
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
    fun loadDictionary(type: DictionaryType, language: String? = _uiState.value.selectedLanguage) {
        _uiState.update {
            it.copy(isLoading = true, selectedType = type, selectedLanguage = language, editingEntry = null)
        }
        viewModelScope.launch {
            repository.loadDictionary(type, language)
                .onSuccess { entries ->
                    _uiState.update { it.copy(entries = entries, isLoading = false) }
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
     * Save an entry to the current dictionary.
     * @param entry The entry to save
     */
    fun saveEntry(entry: DictionaryEntry) {
        viewModelScope.launch {
            repository.saveEntry(entry)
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
                .onFailure { e ->
                    _uiState.update { it.copy(error = e.message) }
                }
        }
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
        saveEntry(duplicate)
    }

    /**
     * Set the entry being edited.
     * @param entry The entry to edit, or null for a new entry
     */
    fun setEditingEntry(entry: DictionaryEntry?) {
        _uiState.update { it.copy(editingEntry = entry) }
    }

    /**
     * Clear any error message.
     */
    fun clearError() {
        _uiState.update { it.copy(error = null) }
    }
}
