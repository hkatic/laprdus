package com.hrvojekatic.laprdus

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.getValue
import androidx.hilt.lifecycle.viewmodel.compose.hiltViewModel
import androidx.navigation.NavBackStackEntry
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.rememberNavController
import com.hrvojekatic.laprdus.data.DictionaryEntry
import com.hrvojekatic.laprdus.ui.screens.DictionaryEditScreen
import com.hrvojekatic.laprdus.ui.screens.DictionaryListScreen
import com.hrvojekatic.laprdus.ui.theme.LaprdusTheme
import com.hrvojekatic.laprdus.viewmodel.DictionaryViewModel
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dagger.hilt.android.AndroidEntryPoint

/**
 * Activity for managing user dictionaries.
 * Provides screens for viewing, adding, editing, and deleting dictionary entries.
 */
@AndroidEntryPoint
class DictionaryActivity : ComponentActivity() {

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)

        setContent {
            LaprdusTheme {
                val navController = rememberNavController()
                val viewModel: DictionaryViewModel = hiltViewModel()
                val uiState by viewModel.uiState.collectAsStateWithLifecycle()

                NavHost(
                    navController = navController,
                    startDestination = "list"
                ) {
                    // A screen takes taps until the change to the other one has
                    // ended. A second one on Save or Back stored the entry again
                    // and closed the list too, which left the window empty, and
                    // one on Add opened a second form (ISSUES.md I-293).
                    val isOpen = { screen: NavBackStackEntry ->
                        navController.currentBackStackEntry?.id == screen.id
                    }
                    composable("list") { screen ->
                        val edit = { entry: DictionaryEntry? ->
                            if (isOpen(screen)) {
                                viewModel.setEditingEntry(entry)
                                navController.navigate("edit")
                            }
                        }
                        DictionaryListScreen(
                            uiState = uiState,
                            onNavigateBack = { finish() },
                            onTypeSelected = { type -> viewModel.loadDictionary(type) },
                            onLanguageSelected = viewModel::selectLanguage,
                            onEntryClick = { entry -> edit(entry) },
                            onAddEntry = { edit(null) },
                            onDeleteEntry = { entryId ->
                                viewModel.deleteEntry(entryId)
                            },
                            onDuplicateEntry = { entry ->
                                viewModel.duplicateEntry(entry)
                            },
                            onClearError = viewModel::clearError,
                            onNoticeShown = viewModel::noticeShown
                        )
                    }
                    composable("edit") { screen ->
                        DictionaryEditScreen(
                            type = uiState.selectedType,
                            fileLanguage = uiState.selectedLanguage,
                            entry = uiState.editingEntry,
                            onNavigateBack = { if (isOpen(screen)) navController.popBackStack() },
                            onSave = { entry ->
                                if (isOpen(screen)) viewModel.saveEntry(entry)
                            },
                            onDelete = { entryId ->
                                if (isOpen(screen)) viewModel.deleteEntry(entryId)
                            },
                            onDuplicate = { entry ->
                                if (isOpen(screen)) viewModel.duplicateEntry(entry)
                            }
                        )
                    }
                }
            }
        }
    }
}
