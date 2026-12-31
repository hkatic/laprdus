// -*- coding: utf-8 -*-
// resource.h - Resource definitions for LaprdusTTS configuration GUI

#ifndef LAPRDUS_CONFIG_RESOURCE_H
#define LAPRDUS_CONFIG_RESOURCE_H

// Dialog
#define IDD_CONFIG_DIALOG       100

// Application icon
#define IDI_APP_ICON            101

// Group boxes
#define IDC_GROUP_VOICE         1001
#define IDC_GROUP_PAUSES        1002
#define IDC_GROUP_OPTIONS       1003
#define IDC_GROUP_DICTIONARIES  1004

// The note on the voices (no voice choice since 2026-12-01: SAPI5 programs
// choose the voice by token)
#define IDC_VOICE_NOTE          1010

// Speed controls
#define IDC_SPEED_LABEL         1020
#define IDC_SPEED_SLIDER        1021
#define IDC_SPEED_VALUE         1022
#define IDC_FORCE_SPEED         1023

// Pitch controls
#define IDC_PITCH_LABEL         1030
#define IDC_PITCH_SLIDER        1031
#define IDC_PITCH_VALUE         1032
#define IDC_FORCE_PITCH         1033

// Volume controls
#define IDC_VOLUME_LABEL        1040
#define IDC_VOLUME_SLIDER       1041
#define IDC_VOLUME_VALUE        1042
#define IDC_FORCE_VOLUME        1043
#define IDC_VOICE_QUALITY_BUTTON 1044  // opens the voice quality dialog
#define IDC_VOLUME_BOOST_LABEL  1045   // louder or quieter speech, 50 as it is
#define IDC_VOLUME_BOOST_SLIDER 1046
#define IDC_VOLUME_BOOST_VALUE  1047

// Pause controls
#define IDC_COMMA_LABEL         1050
#define IDC_COMMA_SLIDER        1051
#define IDC_COMMA_VALUE         1052

#define IDC_SENTENCE_LABEL      1060
#define IDC_SENTENCE_SLIDER     1061
#define IDC_SENTENCE_VALUE      1062

#define IDC_NEWLINE_LABEL       1070
#define IDC_NEWLINE_SLIDER      1071
#define IDC_NEWLINE_VALUE       1072

#define IDC_WORD_LABEL          1053   // the pause between words (2026-12-22)
#define IDC_WORD_SLIDER         1054
#define IDC_WORD_VALUE          1055

// Inflection level and acceleration (every voice)
#define IDC_INFLECTION_LABEL    1075
#define IDC_INFLECTION_SLIDER   1076
#define IDC_INFLECTION_VALUE    1077
#define IDC_ACCELERATION_LABEL  1078
#define IDC_ACCELERATION_SLIDER 1079
#define IDC_ACCELERATION_VALUE  1084

// Spelling speed (in the pauses group)
#define IDC_SPELLING_SPEED_LABEL  1073
#define IDC_SPELLING_SPEED_SLIDER 1074
#define IDC_SPELLING_SPEED_VALUE  1085

// Options checkboxes
#define IDC_EMOJI_CHECK         1081
#define IDC_DIGITS_CHECK        1082
#define IDC_SPELLING_SOUNDS_CHECK 1086   // spell letters by their sounds, not names
#define IDC_VOICE_TAGS_CHECK    1088   // voice tags in the text, written with a backquote

// Buttons
#define IDC_TEST_BUTTON         1090
#define IDC_APPLY_BUTTON        1091
// IDOK and IDCANCEL are predefined in Windows

// User dictionary controls (in main dialog)
#define IDC_USER_DICT_CHECK     1095
#define IDC_DICT_BUTTON         1096

// Dictionary Management Dialog
#define IDD_DICTIONARY_DIALOG   200
#define IDC_DICT_TYPE_LABEL     2001
#define IDC_DICT_TYPE_COMBO     2002
#define IDC_DICT_LISTVIEW       2003
#define IDC_DICT_ADD            2004
#define IDC_DICT_EDIT           2005
#define IDC_DICT_DUPLICATE      2006
#define IDC_DICT_DELETE         2007
#define IDC_DICT_CLOSE          2008
#define IDC_DICT_LANG_LABEL     2009
#define IDC_DICT_LANG_COMBO     2010

// Dictionary Entry Editor Dialog
#define IDD_DICT_ENTRY_DIALOG       201
#define IDC_ENTRY_ORIGINAL_LABEL    2101
#define IDC_ENTRY_ORIGINAL_EDIT     2102
#define IDC_ENTRY_REPLACEMENT_LABEL 2103
#define IDC_ENTRY_REPLACEMENT_EDIT  2104
#define IDC_ENTRY_COMMENT_LABEL     2105
#define IDC_ENTRY_COMMENT_EDIT      2106
#define IDC_ENTRY_CASE_SENSITIVE    2107
#define IDC_ENTRY_WHOLE_WORD        2108

// Accent Lexicon Entry Editor Dialog
#define IDD_ACCENT_ENTRY_DIALOG     202
#define IDC_ACCENT_ENTRY_LABEL      2201
#define IDC_ACCENT_ENTRY_EDIT       2202
#define IDC_ACCENT_KIND_LABEL       2203
#define IDC_ACCENT_KIND_COMBO       2204
#define IDC_ACCENT_LANG_LABEL       2205
#define IDC_ACCENT_LANG_COMBO       2206
#define IDC_ACCENT_COMMENT_LABEL    2207
#define IDC_ACCENT_COMMENT_EDIT     2208
#define IDC_ACCENT_HELP             2209

// Voice Quality Dialog: head size, breathiness, roughness, brightness
// (0-100 each, 50 = the voice as it is), after the voice-parameter model of a classic formant synthesizer,
// and bass and treble (2026-12-01)
#define IDD_VOICE_QUALITY_DIALOG    203
#define IDC_VOICE_QUALITY_HELP      2301
#define IDC_HEAD_SIZE_LABEL         2302
#define IDC_HEAD_SIZE_SLIDER        2303
#define IDC_HEAD_SIZE_VALUE         2304
#define IDC_BREATHINESS_LABEL       2305
#define IDC_BREATHINESS_SLIDER      2306
#define IDC_BREATHINESS_VALUE       2307
#define IDC_ROUGHNESS_LABEL         2308
#define IDC_ROUGHNESS_SLIDER        2309
#define IDC_ROUGHNESS_VALUE         2310
#define IDC_BRIGHTNESS_LABEL        2311
#define IDC_BRIGHTNESS_SLIDER       2312
#define IDC_BRIGHTNESS_VALUE        2313
#define IDC_VOICE_QUALITY_RESTORE   2314
#define IDC_BASS_LABEL              2315
#define IDC_BASS_SLIDER             2316
#define IDC_BASS_VALUE              2317
#define IDC_TREBLE_LABEL            2318
#define IDC_TREBLE_SLIDER           2319
#define IDC_TREBLE_VALUE            2320
#define IDC_MID_LABEL               2321
#define IDC_MID_SLIDER              2322
#define IDC_MID_VALUE               2323

// String IDs
#define IDS_APP_TITLE           1100
#define IDS_GROUP_VOICE         1101
#define IDS_SPEED_LABEL         1103
#define IDS_FORCE_SPEED         1104
#define IDS_PITCH_LABEL         1105
#define IDS_FORCE_PITCH         1106
#define IDS_VOLUME_LABEL        1107
#define IDS_FORCE_VOLUME        1108
#define IDS_GROUP_PAUSES        1109
#define IDS_COMMA_LABEL         1110
#define IDS_SENTENCE_LABEL      1111
#define IDS_NEWLINE_LABEL       1112
#define IDS_GROUP_OPTIONS       1113
#define IDS_EMOJI               1115
#define IDS_DIGITS              1116
#define IDS_TEST                1117
#define IDS_OK                  1118
#define IDS_CANCEL              1119
#define IDS_APPLY               1120
// 1121 was IDS_VALUE_SPEED ("%.1fx") until 2026-12-02: every slider is in percent
#define IDS_VALUE_PERCENT       1122  // "%d%%"
#define IDS_VALUE_MS            1123  // "%d ms"
#define IDS_INFLECTION_LABEL    1125
#define IDS_ACCELERATION_LABEL  1126
#define IDS_VALUE_WPM           1127  // "%d%% (%d WPM)"
#define IDS_SPELLING_SPEED_LABEL 1128
#define IDS_SPELLING_SOUNDS     1129
#define IDS_VOLUME_BOOST        1258

// The note on the voices in the main dialog
#define IDS_VOICE_NOTE          1137

// Test text
#define IDS_TEST_TEXT           1140

// Dictionary dialog strings
#define IDS_USER_DICT_CHECK         1200
#define IDS_DICT_BUTTON             1201
#define IDS_DICT_DIALOG_TITLE       1202
#define IDS_DICT_TYPE_LABEL         1203
#define IDS_DICT_TYPE_MAIN          1204
#define IDS_DICT_TYPE_SPELLING      1205
#define IDS_DICT_TYPE_EMOJI         1206
#define IDS_DICT_COL_ORIGINAL       1207
#define IDS_DICT_COL_REPLACEMENT    1208
#define IDS_DICT_COL_CASE           1209
#define IDS_DICT_COL_WHOLE_WORD     1210
#define IDS_DICT_COL_COMMENT        1211
#define IDS_DICT_ADD                1212
#define IDS_DICT_EDIT               1213
#define IDS_DICT_DUPLICATE          1214
#define IDS_DICT_DELETE             1215
#define IDS_DICT_CLOSE              1216
#define IDS_ENTRY_DIALOG_TITLE_ADD  1217
#define IDS_ENTRY_DIALOG_TITLE_EDIT 1218
#define IDS_ENTRY_ORIGINAL_LABEL    1219
#define IDS_ENTRY_REPLACEMENT_LABEL 1220
#define IDS_ENTRY_COMMENT_LABEL     1221
#define IDS_ENTRY_CASE_SENSITIVE    1222
#define IDS_ENTRY_WHOLE_WORD        1223
#define IDS_ERROR_FILE_CREATE       1230
#define IDS_ERROR_FILE_WRITE        1231
#define IDS_ERROR_FILE_READ         1232  // "%s" = the file's name
#define IDS_ERROR_INVALID_ENTRY     1233
#define IDS_YES                     1234
#define IDS_NO                      1235
#define IDS_GROUP_DICTIONARIES      1236
// settings.json that cannot be read or written, a dictionary that cannot be written (2026-12-29)
#define IDS_ERROR_SETTINGS_READ     1237
#define IDS_ERROR_SETTINGS_WRITE    1238
#define IDS_ERROR_NOT_SAVED         1239  // a question, after IDS_ERROR_FILE_WRITE
// Accent lexicon (accents.json)
#define IDS_DICT_TYPE_ACCENTS       1240
#define IDS_DICT_COL_ENTRY          1241
#define IDS_DICT_COL_KIND           1242
#define IDS_DICT_COL_LANGUAGE       1243
#define IDS_ACCENT_KIND_WORD        1244
#define IDS_ACCENT_KIND_VERB        1245
#define IDS_ACCENT_LANG_ALL         1246
#define IDS_ACCENT_LANG_HR          1247
#define IDS_ACCENT_LANG_SR          1248
#define IDS_ACCENT_LANG_BS          1249
#define IDS_ACCENT_DIALOG_TITLE_ADD 1250
#define IDS_ACCENT_DIALOG_TITLE_EDIT 1251
#define IDS_ACCENT_ENTRY_LABEL      1252
#define IDS_ACCENT_KIND_LABEL       1253
#define IDS_ACCENT_LANG_LABEL       1254
#define IDS_ACCENT_HELP             1255
#define IDS_ERROR_ACCENT_EMPTY      1256
#define IDS_ERROR_ACCENT_INVALID    1257  // "%s" = the parser's reason
#define IDS_ACCENT_LANG_SL          1259
#define IDS_ACCENT_LANG_PL          1271
#define IDS_ERROR_TITLE             1260
// 1261 was IDS_DECIMAL_SEPARATOR until 2026-12-02: no value has decimals
#define IDS_DUPLICATE_SUFFIX        1262  // " (copy)", after a duplicated entry's text
// Voice quality dialog
#define IDS_VOICE_QUALITY_BUTTON    1263  // "Voice &quality..." in the main dialog
#define IDS_VOICE_QUALITY_TITLE     1264
#define IDS_VOICE_QUALITY_HELP      1265
#define IDS_HEAD_SIZE_LABEL         1266
#define IDS_BREATHINESS_LABEL       1267
#define IDS_ROUGHNESS_LABEL         1268
#define IDS_BRIGHTNESS_LABEL        1269
#define IDS_VOICE_QUALITY_RESTORE   1270
// The dictionary editor's language (2026-12-01)
#define IDS_DICT_LANG_LABEL         1272
// Bass and treble in the voice quality dialog (2026-12-01), midrange (2026-12-02)
#define IDS_BASS_LABEL              1273
#define IDS_TREBLE_LABEL            1274
#define IDS_MID_LABEL               1275
// Spanish in the lists of languages (2026-12-03)
#define IDS_ACCENT_LANG_ES          1276
// English in the lists of languages (2026-12-08)
#define IDS_ACCENT_LANG_EN          1277
// The pause between words and the voice tags (2026-12-22)
#define IDS_WORD_LABEL              1278
#define IDS_VOICE_TAGS              1279

#endif // LAPRDUS_CONFIG_RESOURCE_H
