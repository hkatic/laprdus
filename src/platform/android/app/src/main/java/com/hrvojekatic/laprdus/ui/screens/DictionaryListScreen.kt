package com.hrvojekatic.laprdus.ui.screens

import androidx.annotation.StringRes
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExposedDropdownMenuBox
import androidx.compose.material3.ExposedDropdownMenuDefaults
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ListItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ExposedDropdownMenuAnchorType
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LocalLifecycleOwner
import com.hrvojekatic.laprdus.R
import com.hrvojekatic.laprdus.data.DictionaryEntry
import com.hrvojekatic.laprdus.data.DictionaryType
import com.hrvojekatic.laprdus.tts.Language
import com.hrvojekatic.laprdus.viewmodel.DictionaryAction
import com.hrvojekatic.laprdus.viewmodel.DictionaryUiState
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.first

/**
 * How long after the screen has appeared a message waits, ms: TalkBack's
 * focus arrives in that time (measured on the S22, Samsung TalkBack 16).
 */
private const val SETTLE_MS = 1_000L

/** The message that confirms an action on an entry. */
@get:StringRes
private val DictionaryAction.message: Int
    get() = when (this) {
        DictionaryAction.ADDED -> R.string.dict_notice_added
        DictionaryAction.SAVED -> R.string.dict_notice_saved
        DictionaryAction.DUPLICATED -> R.string.dict_notice_duplicated
        DictionaryAction.DELETED -> R.string.dict_notice_deleted
    }

/**
 * Screen for listing and managing dictionary entries: the type and the
 * language of the dictionary file (every language, or one), then its entries.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DictionaryListScreen(
    uiState: DictionaryUiState,
    onNavigateBack: () -> Unit,
    onTypeSelected: (DictionaryType) -> Unit,
    onLanguageSelected: (String?) -> Unit,
    onEntryClick: (DictionaryEntry) -> Unit,
    onAddEntry: () -> Unit,
    onDeleteEntry: (String) -> Unit,
    onDuplicateEntry: (DictionaryEntry) -> Unit,
    onClearError: () -> Unit,
    onNoticeShown: (Long) -> Unit
) {
    val snackbarHostState = remember { SnackbarHostState() }

    // Action menu state
    var menuEntry by remember { mutableStateOf<DictionaryEntry?>(null) }
    var showDeleteConfirm by remember { mutableStateOf(false) }

    // Show error in snackbar
    LaunchedEffect(uiState.error) {
        uiState.error?.let { error ->
            snackbarHostState.showSnackbar(error)
            onClearError()
        }
    }

    // An entry added, saved, duplicated or deleted is confirmed in a short
    // message that goes by itself (Material: a snackbar, not a toast, for
    // feedback inside the app). The snackbar is a polite live region, so
    // TalkBack says it without moving its focus. The edit screen returns
    // here after its actions, so their messages are shown here too, once the
    // screen has settled: TalkBack moves its focus to the new screen, and
    // what it says then drops a message that came before it. A newer notice
    // restarts the effect and replaces the message on screen.
    val notice = uiState.notice
    val noticeText = notice?.let { stringResource(it.action.message) }
    val lifecycle = LocalLifecycleOwner.current.lifecycle
    var settled by remember { mutableStateOf(false) }
    LaunchedEffect(lifecycle) {
        // Resumed only when the transition from the edit screen has ended
        lifecycle.currentStateFlow.first { it.isAtLeast(Lifecycle.State.RESUMED) }
        delay(SETTLE_MS)
        settled = true
    }
    LaunchedEffect(notice, settled) {
        if (settled && notice != null && noticeText != null) {
            snackbarHostState.showSnackbar(noticeText)
            onNoticeShown(notice.id)
        }
    }

    Scaffold(
        topBar = {
            TopAppBar(
                title = {
                    Text(
                        text = stringResource(R.string.dict_screen_title),
                        modifier = Modifier.semantics { heading() }
                    )
                },
                navigationIcon = {
                    IconButton(onClick = onNavigateBack) {
                        Icon(
                            painter = painterResource(R.drawable.ic_arrow_back),
                            contentDescription = stringResource(R.string.cd_back_button)
                        )
                    }
                }
            )
        },
        floatingActionButton = {
            val addEntryDesc = stringResource(R.string.dict_add_entry)
            FloatingActionButton(
                onClick = onAddEntry,
                modifier = Modifier.semantics {
                    contentDescription = addEntryDesc
                }
            ) {
                Icon(
                    painter = painterResource(R.drawable.ic_add),
                    contentDescription = null
                )
            }
        },
        snackbarHost = { SnackbarHost(snackbarHostState) }
    ) { paddingValues ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(paddingValues)
        ) {
            // The dictionary file: its type, then its language
            DictionaryTypeSelector(
                selectedType = uiState.selectedType,
                onTypeSelected = onTypeSelected,
                modifier = Modifier.padding(start = 16.dp, end = 16.dp, top = 16.dp, bottom = 8.dp)
            )
            DictionaryLanguageSelector(
                selectedLanguage = uiState.selectedLanguage,
                onLanguageSelected = onLanguageSelected,
                modifier = Modifier.padding(start = 16.dp, end = 16.dp, bottom = 16.dp)
            )

            when {
                uiState.isLoading -> {
                    Box(
                        modifier = Modifier.fillMaxSize(),
                        contentAlignment = Alignment.Center
                    ) {
                        CircularProgressIndicator()
                    }
                }
                uiState.entries.isEmpty() -> {
                    Box(
                        modifier = Modifier.fillMaxSize(),
                        contentAlignment = Alignment.Center
                    ) {
                        Text(
                            text = stringResource(R.string.dict_empty_list),
                            style = MaterialTheme.typography.bodyLarge,
                            color = MaterialTheme.colorScheme.onSurfaceVariant
                        )
                    }
                }
                else -> {
                    LazyColumn(
                        modifier = Modifier.fillMaxSize()
                    ) {
                        items(
                            items = uiState.entries,
                            key = { it.id }
                        ) { entry ->
                            DictionaryEntryItem(
                                entry = entry,
                                type = uiState.selectedType,
                                fileLanguage = uiState.selectedLanguage,
                                onClick = { menuEntry = entry }
                            )
                        }
                    }
                }
            }
        }
    }

    // Action menu dialog
    menuEntry?.let { entry ->
        if (!showDeleteConfirm) {
            AlertDialog(
                onDismissRequest = { menuEntry = null },
                title = {
                    Text(
                        text = entry.grapheme,
                        modifier = Modifier.semantics { heading() }
                    )
                },
                text = {
                    Column {
                        TextButton(
                            onClick = {
                                menuEntry = null
                                onEntryClick(entry)
                            },
                            modifier = Modifier.fillMaxWidth()
                        ) {
                            Text(stringResource(R.string.dict_action_edit))
                        }
                        TextButton(
                            onClick = {
                                menuEntry = null
                                onDuplicateEntry(entry)
                            },
                            modifier = Modifier.fillMaxWidth()
                        ) {
                            Text(stringResource(R.string.dict_action_duplicate))
                        }
                        TextButton(
                            onClick = { showDeleteConfirm = true },
                            modifier = Modifier.fillMaxWidth()
                        ) {
                            Text(
                                text = stringResource(R.string.dict_action_delete),
                                color = MaterialTheme.colorScheme.error
                            )
                        }
                    }
                },
                confirmButton = {}
            )
        } else {
            // Delete confirmation dialog
            AlertDialog(
                onDismissRequest = {
                    showDeleteConfirm = false
                    menuEntry = null
                },
                title = {
                    Text(
                        text = stringResource(R.string.dict_delete_confirm_title),
                        modifier = Modifier.semantics { heading() }
                    )
                },
                text = { Text(stringResource(R.string.dict_delete_confirm_message)) },
                confirmButton = {
                    TextButton(
                        onClick = {
                            showDeleteConfirm = false
                            val entryId = entry.id
                            menuEntry = null
                            onDeleteEntry(entryId)
                        }
                    ) {
                        Text(stringResource(R.string.dict_delete))
                    }
                },
                dismissButton = {
                    TextButton(
                        onClick = {
                            showDeleteConfirm = false
                            menuEntry = null
                        }
                    ) {
                        Text(stringResource(R.string.cancel))
                    }
                }
            )
        }
    }
}

/**
 * Dropdown for selecting dictionary type.
 */
@Composable
private fun DictionaryTypeSelector(
    selectedType: DictionaryType,
    onTypeSelected: (DictionaryType) -> Unit,
    modifier: Modifier = Modifier
) {
    DictionaryDropdown(
        label = stringResource(R.string.dict_type_label),
        selectLabel = stringResource(R.string.cd_dict_type_dropdown_desc),
        options = listOf(
            DictionaryType.MAIN to stringResource(R.string.dict_type_main),
            DictionaryType.SPELLING to stringResource(R.string.dict_type_spelling),
            DictionaryType.EMOJI to stringResource(R.string.dict_type_emoji),
            DictionaryType.ACCENTS to stringResource(R.string.dict_type_accents)
        ),
        selected = selectedType,
        onSelected = onTypeSelected,
        modifier = modifier
    )
}

/**
 * Dropdown for selecting the language of the dictionary file: all languages
 * (`user.json`) or one of them (`user_sl.json`), whose entries apply only
 * while that language is spoken.
 */
@Composable
private fun DictionaryLanguageSelector(
    selectedLanguage: String?,
    onLanguageSelected: (String?) -> Unit,
    modifier: Modifier = Modifier
) {
    DictionaryDropdown(
        label = stringResource(R.string.dict_language_label),
        selectLabel = stringResource(R.string.cd_dict_language_dropdown_desc),
        // English once: its three accents share their dictionary files
        options = (listOf<String?>(null) + Language.DICTIONARIES).map { it to accentLanguageName(it.orEmpty()) },
        selected = selectedLanguage,
        onSelected = onLanguageSelected,
        modifier = modifier
    )
}

/**
 * A labeled dropdown of the list screen.
 *
 * Accessibility: Uses Role.DropdownList for native TalkBack role announcement.
 * Parent Row merges descendants and provides contentDescription + stateDescription.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun <T> DictionaryDropdown(
    label: String,
    selectLabel: String,
    options: List<Pair<T, String>>,
    selected: T,
    onSelected: (T) -> Unit,
    modifier: Modifier = Modifier
) {
    var expanded by remember { mutableStateOf(false) }
    val selectedLabel = options.firstOrNull { it.first == selected }?.second ?: ""

    Row(
        modifier = modifier
            .fillMaxWidth()
            .semantics(mergeDescendants = true) {
                isTraversalGroup = true
                contentDescription = label
                stateDescription = selectedLabel
            }
            .clickable(
                role = Role.DropdownList,
                onClickLabel = selectLabel
            ) { expanded = true },
        verticalAlignment = Alignment.CenterVertically
    ) {
        Text(
            text = label,
            style = MaterialTheme.typography.bodyLarge,
            modifier = Modifier.clearAndSetSemantics {}
        )
        Spacer(modifier = Modifier.width(8.dp))
        ExposedDropdownMenuBox(
            expanded = expanded,
            onExpandedChange = { expanded = it },
            modifier = Modifier
                .weight(1f)
                .clearAndSetSemantics {}
        ) {
            OutlinedTextField(
                value = selectedLabel,
                onValueChange = {},
                readOnly = true,
                singleLine = true,
                trailingIcon = { ExposedDropdownMenuDefaults.TrailingIcon(expanded = expanded) },
                modifier = Modifier
                    .fillMaxWidth()
                    .menuAnchor(ExposedDropdownMenuAnchorType.PrimaryNotEditable)
                    .clearAndSetSemantics {}
            )
            ExposedDropdownMenu(
                expanded = expanded,
                onDismissRequest = { expanded = false }
            ) {
                options.forEach { (value, text) ->
                    DropdownMenuItem(
                        text = { Text(text) },
                        onClick = {
                            onSelected(value)
                            expanded = false
                        }
                    )
                }
            }
        }
    }
}

/**
 * List item for a dictionary entry. An accent lexicon entry shows its kind
 * and language under the entry instead of a replacement; in the file of one
 * language ([fileLanguage]) an entry without a language is of that language.
 */
@Composable
private fun DictionaryEntryItem(
    entry: DictionaryEntry,
    type: DictionaryType,
    fileLanguage: String?,
    onClick: () -> Unit
) {
    val detail = if (type == DictionaryType.ACCENTS) {
        val kind = stringResource(if (entry.verb) R.string.dict_accent_kind_verb else R.string.dict_accent_kind_word)
        val language = accentLanguageName(entry.language.ifEmpty { fileLanguage.orEmpty() })
        if (entry.comment.isEmpty()) "$kind, $language" else "$kind, $language, ${entry.comment}"
    } else {
        entry.phoneme
    }
    val entryDescription = "${entry.grapheme}, $detail"
    val actionLabel = stringResource(R.string.dict_action_edit)

    ListItem(
        headlineContent = { Text(entry.grapheme, modifier = Modifier.clearAndSetSemantics {}) },
        supportingContent = { Text(detail, modifier = Modifier.clearAndSetSemantics {}) },
        modifier = Modifier
            .semantics(mergeDescendants = true) {
                isTraversalGroup = true
                contentDescription = entryDescription
            }
            .clickable(onClickLabel = actionLabel, onClick = onClick)
    )
    HorizontalDivider()
}

/** The language of an accent lexicon entry or a dictionary file as the user reads it ("" is every language). */
@Composable
internal fun accentLanguageName(code: String): String = when (code) {
    "hr" -> stringResource(R.string.language_croatian)
    "sr" -> stringResource(R.string.language_serbian)
    "bs" -> stringResource(R.string.language_bosnian)
    "sl" -> stringResource(R.string.language_slovenian)
    "pl" -> stringResource(R.string.language_polish)
    "es" -> stringResource(R.string.language_spanish)
    // English in its three accents, and an entry written by hand for one
    Language.ENGLISH_DICTIONARIES -> stringResource(R.string.language_english)
    Language.ENGLISH_US -> stringResource(R.string.language_english_us)
    Language.ENGLISH_GB -> stringResource(R.string.language_english_gb)
    Language.ENGLISH_AU -> stringResource(R.string.language_english_au)
    "" -> stringResource(R.string.dict_accent_language_all)
    else -> code
}
