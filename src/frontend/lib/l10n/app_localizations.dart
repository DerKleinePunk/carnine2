import 'package:flutter/material.dart';

import 'app_text_key.dart';
import 'translations/cs.dart';
import 'translations/da.dart';
import 'translations/de.dart';
import 'translations/en.dart';
import 'translations/es.dart';
import 'translations/fr.dart';
import 'translations/hu.dart';
import 'translations/it.dart';
import 'translations/ja.dart';
import 'translations/nl.dart';
import 'translations/pl.dart';
import 'translations/pt.dart';
import 'translations/sv.dart';
import 'translations/tr.dart';
import 'translations/zh.dart';

export 'app_text_key.dart';

/// App-localized strings for all supported frontend languages.
///
/// Adding a visible string: introduce a key in [AppTextKey]
/// (`lib/l10n/app_text_key.dart`), add its value for every locale in
/// `lib/l10n/translations/`, then consume it through [AppLocalizations.text].
class AppLocalizations {
  const AppLocalizations(this.locale);

  static const Locale defaultLocale = Locale('de');
  static const Locale fallbackLocale = Locale('en');
  static const List<Locale> supportedLocales = <Locale>[
    defaultLocale,
    fallbackLocale,
    Locale('fr'),
    Locale('es'),
    Locale('it'),
    Locale('zh'),
    Locale('ja'),
    Locale('nl'),
    Locale('pl'),
    Locale('hu'),
    Locale('tr'),
    Locale('pt'),
    Locale('cs'),
    Locale('sv'),
    Locale('da'),
  ];

  static const LocalizationsDelegate<AppLocalizations> delegate =
      _AppLocalizationsDelegate();

  final Locale locale;

  static const Map<String, Map<AppTextKey, String>> _values =
      <String, Map<AppTextKey, String>>{
        'de': deTranslations,
        'en': enTranslations,
        'fr': frTranslations,
        'es': esTranslations,
        'it': itTranslations,
        'zh': zhTranslations,
        'ja': jaTranslations,
        'nl': nlTranslations,
        'pl': plTranslations,
        'hu': huTranslations,
        'tr': trTranslations,
        'pt': ptTranslations,
        'cs': csTranslations,
        'sv': svTranslations,
        'da': daTranslations,
      };

  static AppLocalizations of(BuildContext context) {
    final localizations = Localizations.of<AppLocalizations>(
      context,
      AppLocalizations,
    );
    if (localizations == null) {
      throw StateError('AppLocalizations is not available in this context.');
    }

    return localizations;
  }

  /// True if this language has its own text for [key], rather than falling
  /// back to English.
  bool hasOwnText(AppTextKey key) =>
      _values[locale.languageCode]?.containsKey(key) ?? false;

  /// Resolves a translated string and falls back to English for missing keys.
  String text(AppTextKey key) {
    final languageValues = _values[locale.languageCode];
    final fallbackValues = _values[fallbackLocale.languageCode];

    return languageValues?[key] ?? fallbackValues?[key] ?? key.name;
  }

  /// Decimal separator of the language: a point in English, Chinese and
  /// Japanese, a comma in all other supported languages.
  String get decimalSeparator => switch (locale.languageCode) {
    'en' || 'zh' || 'ja' => '.',
    _ => ',',
  };

  /// [celsius] with one decimal in the language's notation; `–` without.
  String thermalWarningMessage(double? celsius) {
    final temperature = celsius == null
        ? '–'
        : celsius.toStringAsFixed(1).replaceFirst('.', decimalSeparator);
    return text(
      AppTextKey.thermalWarningMessage,
    ).replaceFirst('{temperature}', temperature);
  }

  String mediaQueuePositionLine({required int index, required int count}) {
    return text(AppTextKey.mediaQueuePositionLine)
        .replaceFirst('{index}', index.toString())
        .replaceFirst('{count}', count.toString());
  }

  String mediaScanProgressLine({
    required int processed,
    required int imported,
  }) {
    return text(AppTextKey.mediaScanProgressLine)
        .replaceFirst('{processed}', processed.toString())
        .replaceFirst('{imported}', imported.toString());
  }

  String mediaUnavailableSemantic(String title) {
    return text(
      AppTextKey.mediaUnavailableSemantic,
    ).replaceFirst('{title}', title);
  }

  String mediaPlayTrackSemantic(String title) {
    return text(
      AppTextKey.mediaPlayTrackSemantic,
    ).replaceFirst('{title}', title);
  }

  String mediaPlaylistOpenSemantic(String name) {
    return text(
      AppTextKey.mediaPlaylistOpenSemantic,
    ).replaceFirst('{name}', name);
  }

  String mediaPlaylistPlaySemantic(String name) {
    return text(
      AppTextKey.mediaPlaylistPlaySemantic,
    ).replaceFirst('{name}', name);
  }

  String mediaUsbImportBanner({required String label, required int count}) {
    return text(
      AppTextKey.mediaUsbImportBanner,
    ).replaceFirst('{label}', label).replaceFirst('{count}', count.toString());
  }

  String mediaUsbImportSemantic({required String label, required int count}) {
    return text(
      AppTextKey.mediaUsbImportSemantic,
    ).replaceFirst('{label}', label).replaceFirst('{count}', count.toString());
  }

  /// The power supply's firmware on the version tile, e.g. "Netzteil:
  /// V2.4.1" (#154).
  String powerSupplyFirmware(String version) {
    return text(
      AppTextKey.settingsDiagnosticsPowerSupplyFirmware,
    ).replaceFirst('{version}', version);
  }

  /// A sound card the expert page has saved but the device lacks now.
  String expertsMissingChoice(String value) {
    return text(
      AppTextKey.settingsExpertsMissingChoice,
    ).replaceFirst('{value}', value);
  }

  String expertsChanges(int count) {
    return text(
      AppTextKey.settingsExpertsChanges,
    ).replaceFirst('{count}', count.toString());
  }

  /// "Erlaubt: 0 bis 1000", the unit added by the caller.
  String expertsRange(int min, int max) {
    return text(AppTextKey.settingsExpertsRange)
        .replaceFirst('{min}', min.toString())
        .replaceFirst('{max}', max.toString());
  }

  String expertsMaxLength(int count) {
    return text(
      AppTextKey.settingsExpertsMaxLength,
    ).replaceFirst('{count}', count.toString());
  }

  String expertsOutOfRange(int min, int max) {
    return text(AppTextKey.settingsExpertsOutOfRange)
        .replaceFirst('{min}', min.toString())
        .replaceFirst('{max}', max.toString());
  }

  /// "Schreibt in …" with the file, under the switch of the recording (#35).
  String trackWriting(String file) =>
      text(AppTextKey.settingsTrackWriting).replaceFirst('{file}', file);

  /// For screen readers on the lane arrows (#159): how many are right.
  String lanesSemantic({required int count, required int total}) =>
      text(AppTextKey.mapsLanesSemantic)
          .replaceFirst('{count}', count.toString())
          .replaceFirst('{total}', total.toString());

  /// Bluetooth (#284): the phone to remove, the time the pairing window
  /// stays open, the phone paired, how many may be, the phone connected.
  String bluetoothRemoveTitle(String name) =>
      text(AppTextKey.bluetoothRemoveTitle).replaceFirst('{name}', name);

  String bluetoothTimeLeft(String time) =>
      text(AppTextKey.bluetoothPairingTimeLeft).replaceFirst('{time}', time);

  String bluetoothPaired(String name) =>
      text(AppTextKey.bluetoothPairingPaired).replaceFirst('{name}', name);

  String bluetoothLimit(int max) => text(
    AppTextKey.bluetoothPairingLimit,
  ).replaceFirst('{max}', max.toString());

  String bluetoothConnectedTo(String name) =>
      text(AppTextKey.bluetoothConnectedSemantic).replaceFirst('{name}', name);

  /// "Handy (S23+)", the source on the media page; "Handy" without a name
  /// (#284).
  String mediaPhoneSource(String name) => name.isEmpty
      ? text(AppTextKey.mediaPhone)
      : text(AppTextKey.mediaPhoneSource).replaceFirst('{name}', name);

  /// "+12 min Stau" under the arrival (#179).
  String trafficDelay(String duration) =>
      text(AppTextKey.mapsTrafficDelay).replaceFirst('{duration}', duration);

  String trafficJamAhead(String distance) =>
      text(AppTextKey.mapsTrafficJamAhead).replaceFirst('{distance}', distance);

  String trafficClosedAhead(String distance) => text(
    AppTextKey.mapsTrafficClosedAhead,
  ).replaceFirst('{distance}', distance);

  String trafficInJam(String distance) =>
      text(AppTextKey.mapsTrafficInJam).replaceFirst('{distance}', distance);

  String trafficLength(String length) =>
      text(AppTextKey.mapsTrafficLength).replaceFirst('{length}', length);

  String mediaVolumeSemantic(int percent) {
    return text(
      AppTextKey.mediaVolumeSemantic,
    ).replaceFirst('{percent}', percent.toString());
  }

  String mediaPlaylistAddEntrySemantic({
    required String title,
    required String playlist,
  }) {
    return text(
      AppTextKey.mediaPlaylistAddEntrySemantic,
    ).replaceFirst('{title}', title).replaceFirst('{playlist}', playlist);
  }

  String mediaPlaylistDeleteConfirmMessage(String name) {
    return text(
      AppTextKey.mediaPlaylistDeleteConfirmMessage,
    ).replaceFirst('{name}', name);
  }

  String mediaPlaylistEntryRemoveSemantic(String title) {
    return text(
      AppTextKey.mediaPlaylistEntryRemoveSemantic,
    ).replaceFirst('{title}', title);
  }

  /// Appends [AppTextKey.mediaFeatureUnavailableHint] to an existing action
  /// label, for controls that are visible but not yet wired to the backend.
  String mediaUnavailableActionSemantic(AppTextKey actionLabelKey) {
    return '${text(actionLabelKey)} — ${text(AppTextKey.mediaFeatureUnavailableHint)}';
  }

  String keyboardDiacriticOptionsSemantic(String letter) {
    return text(
      AppTextKey.keyboardDiacriticOptionsSemantic,
    ).replaceFirst('{letter}', letter);
  }
}

class _AppLocalizationsDelegate
    extends LocalizationsDelegate<AppLocalizations> {
  const _AppLocalizationsDelegate();

  @override
  bool isSupported(Locale locale) {
    return AppLocalizations.supportedLocales.any(
      (supportedLocale) => supportedLocale.languageCode == locale.languageCode,
    );
  }

  @override
  Future<AppLocalizations> load(Locale locale) async {
    final selectedLocale = isSupported(locale)
        ? Locale(locale.languageCode)
        : AppLocalizations.fallbackLocale;

    return AppLocalizations(selectedLocale);
  }

  @override
  bool shouldReload(_AppLocalizationsDelegate old) => false;
}
