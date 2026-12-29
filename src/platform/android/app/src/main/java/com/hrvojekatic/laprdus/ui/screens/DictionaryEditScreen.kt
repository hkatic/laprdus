package com.hrvojekatic.laprdus.ui.screens

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Checkbox
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExposedDropdownMenuAnchorType
import androidx.compose.material3.ExposedDropdownMenuBox
import androidx.compose.material3.ExposedDropdownMenuDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.foundation.selection.toggleable
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.error
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp
import com.hrvojekatic.laprdus.R
import com.hrvojekatic.laprdus.tts.Language
import com.hrvojekatic.laprdus.data.DictionaryEntry
import com.hrvojekatic.laprdus.data.DictionaryJson
import com.hrvojekatic.laprdus.data.DictionaryType
import com.hrvojekatic.laprdus.tts.LaprdusTTS
import java.util.UUID

/**
 * Screen for adding or editing a dictionary entry. The accent lexicon
 * ([DictionaryType.ACCENTS]) has a form of its own: the entry in the
 * engine's notation, its kind (word or verb), its language and a comment;
 * the engine's parser checks the entry before it is saved. In the file of
 * one language ([fileLanguage], `accents_sl.json`) the entry is of that
 * language: the language is shown and cannot be changed (the engine refuses
 * an entry of another language there).
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DictionaryEditScreen(
    type: DictionaryType,
    fileLanguage: String?,
    entry: DictionaryEntry?,
    onNavigateBack: () -> Unit,
    onSave: (DictionaryEntry) -> Unit,
    onDelete: (String) -> Unit,
    onDuplicate: (DictionaryEntry) -> Unit
) {
    val isEdit = entry != null
    val isAccents = type == DictionaryType.ACCENTS

    // Form state, kept when the phone is turned and when the process ends in
    // the background (ISSUES.md I-293)
    var grapheme by rememberSaveable { mutableStateOf(entry?.grapheme ?: "") }
    var phoneme by rememberSaveable { mutableStateOf(entry?.phoneme ?: "") }
    var comment by rememberSaveable { mutableStateOf(entry?.comment ?: "") }
    var caseSensitive by rememberSaveable { mutableStateOf(entry?.caseSensitive ?: false) }
    var wholeWord by rememberSaveable { mutableStateOf(entry?.wholeWord ?: true) }
    var verb by rememberSaveable { mutableStateOf(entry?.verb ?: false) }
    // In the file of one language the entry is of that language; an English
    // entry written by hand for one accent ("en_gb" in accents_en.json) keeps it
    val ownLanguage = entry?.language?.takeIf { fileLanguage != null && Language.dictionaryCode(it) == fileLanguage }
    var language by rememberSaveable { mutableStateOf(ownLanguage ?: fileLanguage ?: entry?.language ?: "") }

    // Validation state
    var graphemeError by remember { mutableStateOf(false) }
    var phonemeError by remember { mutableStateOf(false) }
    // The engine's reason for refusing an accent entry, or null
    var accentError by remember { mutableStateOf<String?>(null) }

    // Delete confirmation dialog
    var showDeleteDialog by remember { mutableStateOf(false) }

    val title = if (isEdit) {
        stringResource(R.string.dict_entry_title_edit)
    } else {
        stringResource(R.string.dict_entry_title_add)
    }

    Scaffold(
        topBar = {
            TopAppBar(
                title = {
                    Text(
                        text = title,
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
                },
                actions = {
                    if (isEdit) {
                        IconButton(
                            onClick = {
                                onDuplicate(entry)
                                onNavigateBack()
                            }
                        ) {
                            Icon(
                                painter = painterResource(R.drawable.ic_content_copy),
                                contentDescription = stringResource(R.string.dict_duplicate)
                            )
                        }
                        IconButton(onClick = { showDeleteDialog = true }) {
                            Icon(
                                painter = painterResource(R.drawable.ic_delete),
                                contentDescription = stringResource(R.string.dict_delete)
                            )
                        }
                    }
                }
            )
        }
    ) { paddingValues ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(paddingValues)
                .imePadding()
                .padding(16.dp)
                .verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(16.dp)
        ) {
            if (isAccents) {
                AccentEntryForm(
                    text = grapheme,
                    onTextChange = {
                        grapheme = it
                        graphemeError = false
                        accentError = null
                    },
                    textError = when {
                        graphemeError -> stringResource(R.string.dict_error_empty_fields)
                        accentError != null -> stringResource(R.string.dict_accent_error_invalid, accentError ?: "")
                        else -> null
                    },
                    verb = verb,
                    onVerbChange = {
                        verb = it
                        accentError = null
                    },
                    language = language,
                    onLanguageChange = { language = it },
                    languageFixed = fileLanguage != null,
                    comment = comment,
                    onCommentChange = { comment = it }
                )

                Spacer(modifier = Modifier.weight(1f))

                Button(
                    onClick = {
                        val text = grapheme.trim()
                        graphemeError = text.isBlank()
                        if (graphemeError) return@Button
                        val newEntry = DictionaryEntry(
                            id = entry?.id ?: UUID.randomUUID().toString(),
                            grapheme = text,
                            phoneme = "",
                            verb = verb,
                            language = ownLanguage ?: fileLanguage ?: language,
                            comment = comment.trim()
                        )
                        // The engine's own parser decides whether the entry
                        // is well formed, so a typo is caught here and not
                        // silently skipped when the file is loaded.
                        val reason = LaprdusTTS.checkAccentLexicon(DictionaryJson.accentLexiconOf(newEntry))
                        if (reason != null) {
                            accentError = reason
                            return@Button
                        }
                        onSave(newEntry)
                        onNavigateBack()
                    },
                    modifier = Modifier.fillMaxWidth()
                ) {
                    Text(stringResource(R.string.dict_save))
                }
                return@Column
            }

            val emptyField = stringResource(R.string.dict_error_empty_fields)

            // Original string field
            OutlinedTextField(
                value = grapheme,
                onValueChange = {
                    grapheme = it
                    graphemeError = false
                },
                label = { Text(stringResource(R.string.dict_entry_original)) },
                isError = graphemeError,
                supportingText = if (graphemeError) {
                    { Text(emptyField) }
                } else null,
                singleLine = true,
                modifier = Modifier.fillMaxWidth().fieldError(emptyField.takeIf { graphemeError })
            )

            // Replacement string field
            OutlinedTextField(
                value = phoneme,
                onValueChange = {
                    phoneme = it
                    phonemeError = false
                },
                label = { Text(stringResource(R.string.dict_entry_replacement)) },
                isError = phonemeError,
                supportingText = if (phonemeError) {
                    { Text(emptyField) }
                } else null,
                singleLine = true,
                modifier = Modifier.fillMaxWidth().fieldError(emptyField.takeIf { phonemeError })
            )

            // Comment field
            OutlinedTextField(
                value = comment,
                onValueChange = { comment = it },
                label = { Text(stringResource(R.string.dict_entry_comment)) },
                singleLine = false,
                maxLines = 3,
                modifier = Modifier.fillMaxWidth()
            )

            Spacer(modifier = Modifier.height(8.dp))

            // Case sensitive checkbox
            val caseSensitiveLabel = stringResource(R.string.dict_entry_case_sensitive)
            Row(
                verticalAlignment = Alignment.CenterVertically,
                modifier = Modifier
                    .fillMaxWidth()
                    .semantics(mergeDescendants = true) {
                        isTraversalGroup = true
                        contentDescription = caseSensitiveLabel
                    }
                    .toggleable(
                        value = caseSensitive,
                        onValueChange = { caseSensitive = it },
                        role = Role.Checkbox
                    )
            ) {
                Checkbox(
                    checked = caseSensitive,
                    onCheckedChange = null,
                    modifier = Modifier.clearAndSetSemantics { }
                )
                Text(
                    text = caseSensitiveLabel,
                    style = MaterialTheme.typography.bodyLarge,
                    modifier = Modifier.clearAndSetSemantics { }
                )
            }

            // Whole word checkbox
            val wholeWordLabel = stringResource(R.string.dict_entry_whole_word)
            Row(
                verticalAlignment = Alignment.CenterVertically,
                modifier = Modifier
                    .fillMaxWidth()
                    .semantics(mergeDescendants = true) {
                        isTraversalGroup = true
                        contentDescription = wholeWordLabel
                    }
                    .toggleable(
                        value = wholeWord,
                        onValueChange = { wholeWord = it },
                        role = Role.Checkbox
                    )
            ) {
                Checkbox(
                    checked = wholeWord,
                    onCheckedChange = null,
                    modifier = Modifier.clearAndSetSemantics { }
                )
                Text(
                    text = wholeWordLabel,
                    style = MaterialTheme.typography.bodyLarge,
                    modifier = Modifier.clearAndSetSemantics { }
                )
            }

            Spacer(modifier = Modifier.weight(1f))

            // Save button
            Button(
                onClick = {
                    // Validate
                    graphemeError = grapheme.isBlank()
                    phonemeError = phoneme.isBlank()

                    if (!graphemeError && !phonemeError) {
                        val newEntry = DictionaryEntry(
                            id = entry?.id ?: UUID.randomUUID().toString(),
                            grapheme = grapheme.trim(),
                            phoneme = phoneme.trim(),
                            caseSensitive = caseSensitive,
                            wholeWord = wholeWord,
                            comment = comment.trim()
                        )
                        onSave(newEntry)
                        onNavigateBack()
                    }
                },
                modifier = Modifier.fillMaxWidth()
            ) {
                Text(stringResource(R.string.dict_save))
            }
        }
    }

    // Delete confirmation dialog
    if (showDeleteDialog && entry != null) {
        AlertDialog(
            onDismissRequest = { showDeleteDialog = false },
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
                        showDeleteDialog = false
                        onDelete(entry.id)
                        onNavigateBack()
                    }
                ) {
                    Text(stringResource(R.string.dict_delete))
                }
            },
            dismissButton = {
                TextButton(onClick = { showDeleteDialog = false }) {
                    Text(stringResource(R.string.cancel))
                }
            }
        )
    }
}

/**
 * The fields of an accent lexicon entry: the entry text, its kind (word or
 * verb), its language (shown disabled when [languageFixed], the file's own)
 * and a comment, with a reminder of the notation.
 */
@Composable
private fun AccentEntryForm(
    text: String,
    onTextChange: (String) -> Unit,
    textError: String?,
    verb: Boolean,
    onVerbChange: (Boolean) -> Unit,
    language: String,
    onLanguageChange: (String) -> Unit,
    languageFixed: Boolean,
    comment: String,
    onCommentChange: (String) -> Unit
) {
    OutlinedTextField(
        value = text,
        onValueChange = onTextChange,
        label = { Text(stringResource(R.string.dict_accent_entry)) },
        isError = textError != null,
        supportingText = if (textError != null) {
            { Text(textError) }
        } else null,
        singleLine = true,
        modifier = Modifier.fillMaxWidth().fieldError(textError)
    )

    val wordLabel = stringResource(R.string.dict_accent_kind_word)
    val verbLabel = stringResource(R.string.dict_accent_kind_verb)
    AccentDropdown(
        label = stringResource(R.string.dict_accent_kind),
        selectLabel = stringResource(R.string.cd_dict_accent_kind_dropdown_desc),
        options = listOf(false to wordLabel, true to verbLabel),
        selected = verb,
        onSelected = onVerbChange
    )

    AccentDropdown(
        label = stringResource(R.string.dict_accent_language),
        selectLabel = stringResource(R.string.cd_dict_accent_language_dropdown_desc),
        options = (listOf("") + Language.DICTIONARIES + listOfNotNull(language.takeIf { Language.isEnglish(it) }))
            .map { it to accentLanguageName(it) },
        selected = language,
        onSelected = onLanguageChange,
        enabled = !languageFixed
    )

    OutlinedTextField(
        value = comment,
        onValueChange = onCommentChange,
        label = { Text(stringResource(R.string.dict_entry_comment)) },
        singleLine = false,
        maxLines = 3,
        modifier = Modifier.fillMaxWidth()
    )

    Text(
        text = stringResource(R.string.dict_accent_help),
        style = MaterialTheme.typography.bodySmall,
        color = MaterialTheme.colorScheme.onSurfaceVariant
    )
}

/**
 * What is wrong with a field ([message], null for nothing), as TalkBack says it
 * by itself when it appears: after a Save that was refused the focus is still on
 * the button. Without it that is a bare "Invalid input", the reason left out.
 */
private fun Modifier.fieldError(message: String?): Modifier =
    if (message == null) this else semantics { error(message) }

/**
 * A labeled dropdown announced to TalkBack as one control with its label
 * and current value (the same pattern as the dictionary type selector).
 * Disabled ([enabled] false), it shows its value and TalkBack says it is
 * disabled.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun <T> AccentDropdown(
    label: String,
    selectLabel: String,
    options: List<Pair<T, String>>,
    selected: T,
    onSelected: (T) -> Unit,
    enabled: Boolean = true
) {
    var expanded by remember { mutableStateOf(false) }
    val selectedLabel = options.firstOrNull { it.first == selected }?.second ?: ""

    Row(
        modifier = Modifier
            .fillMaxWidth()
            .semantics(mergeDescendants = true) {
                isTraversalGroup = true
                contentDescription = label
                stateDescription = selectedLabel
            }
            .clickable(
                enabled = enabled,
                role = Role.DropdownList,
                onClickLabel = selectLabel
            ) { expanded = true },
        verticalAlignment = Alignment.CenterVertically
    ) {
        ExposedDropdownMenuBox(
            expanded = expanded && enabled,
            onExpandedChange = { expanded = enabled && it },
            modifier = Modifier
                .weight(1f)
                .clearAndSetSemantics {}
        ) {
            OutlinedTextField(
                value = selectedLabel,
                onValueChange = {},
                readOnly = true,
                enabled = enabled,
                singleLine = true,
                label = { Text(label) },
                trailingIcon = { ExposedDropdownMenuDefaults.TrailingIcon(expanded = expanded) },
                modifier = Modifier
                    .fillMaxWidth()
                    .menuAnchor(ExposedDropdownMenuAnchorType.PrimaryNotEditable)
                    .clearAndSetSemantics {}
            )
            ExposedDropdownMenu(
                expanded = expanded && enabled,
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
