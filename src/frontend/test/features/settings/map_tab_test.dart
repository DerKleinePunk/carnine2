import 'package:carnine_frontend/features/maps/data/traffic_setting_store.dart';
import 'package:carnine_frontend/features/maps/domain/track_recording.dart';
import 'package:carnine_frontend/features/maps/presentation/map_follow_zoom_controller.dart';
import 'package:carnine_frontend/features/maps/presentation/traffic_controller.dart';
import 'package:carnine_frontend/features/settings/presentation/models/settings_option_item.dart';
import 'package:carnine_frontend/features/settings/presentation/settings_content.dart';
import 'package:carnine_frontend/features/settings/presentation/settings_controller.dart';
import 'package:carnine_frontend/features/settings/presentation/widgets/settings_choice_button.dart';
import 'package:carnine_frontend/l10n/app_language_controller.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../fakes/fake_announcement_settings_store.dart';
import '../../fakes/fake_map_follow_zoom_store.dart';

/// The backend's `UiState.traffic_enabled`.
class _TrafficStore implements TrafficSettingStore {
  bool saved = false;
  bool failSave = false;
  final List<bool> saves = [];

  @override
  Future<bool> loadTrafficEnabled() async => saved;

  @override
  Future<void> saveTrafficEnabled(bool enabled) async {
    saves.add(enabled);
    if (failSave) {
      throw StateError('save failed');
    }
    saved = enabled;
  }
}

/// The backend's recording, as `GetNavigationStatus` tells it.
class _Recording extends ChangeNotifier implements TrackRecording {
  bool available = true;
  bool enabled = false;
  String file = '';
  bool replay = false;
  bool fail = false;
  final List<bool> switches = [];

  @override
  bool get trackRecordingAvailable => available;

  @override
  bool get trackRecordingEnabled => enabled;

  @override
  String get trackFile => file;

  @override
  bool get trackFromReplay => replay;

  @override
  Future<bool> setTrackRecording({required bool enabled}) async {
    switches.add(enabled);
    if (fail) {
      return false;
    }
    this.enabled = enabled;
    notifyListeners();
    return true;
  }
}

class _Rig {
  final trafficStore = _TrafficStore();
  final recording = _Recording();
  late final TrafficController traffic;
  late final MapFollowZoomController zoom;
  final List<bool> applied = [];

  Widget app(Locale locale) {
    final settings = SettingsController(initialSection: SettingsSection.maps);
    addTearDown(settings.dispose);
    final language = AppLanguageController();
    addTearDown(language.dispose);

    return MaterialApp(
      locale: locale,
      supportedLocales: AppLocalizations.supportedLocales,
      localizationsDelegates: const [
        AppLocalizations.delegate,
        GlobalMaterialLocalizations.delegate,
        GlobalWidgetsLocalizations.delegate,
        GlobalCupertinoLocalizations.delegate,
      ],
      home: Scaffold(
        body: SettingsContent(
          languageController: language,
          controller: settings,
          announcementSettingsStore: FakeAnnouncementSettingsStore(),
          followZoomController: zoom,
          trafficController: traffic,
          trackRecording: recording,
          onRestart: () {},
          onExit: () {},
        ),
      ),
    );
  }
}

Future<_Rig> _open(
  WidgetTester tester, {
  Locale locale = const Locale('de'),
  void Function(_Rig rig)? setUp,
}) async {
  tester.view.physicalSize = const Size(1024, 600);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.resetPhysicalSize);
  addTearDown(tester.view.resetDevicePixelRatio);
  final rig = _Rig();
  rig.traffic = TrafficController(
    store: rig.trafficStore,
    apply: rig.applied.add,
  );
  addTearDown(rig.traffic.dispose);
  rig.zoom = MapFollowZoomController(store: FakeMapFollowZoomStore());
  addTearDown(rig.zoom.dispose);
  setUp?.call(rig);
  await tester.runAsync(rig.zoom.load);
  await tester.runAsync(rig.traffic.load);
  await tester.pumpWidget(rig.app(locale));
  await tester.pumpAndSettle();
  await tester.tap(find.byType(SettingsChoiceButton).at(1));
  await tester.pumpAndSettle();
  return rig;
}

Finder _traffic = find.byKey(const ValueKey('settings-traffic'));
Finder _recording = find.byKey(const ValueKey('settings-recording'));

void main() {
  testWidgets('the tab "Karte": traffic, recording, then the zoom', (
    tester,
  ) async {
    await _open(tester);

    final traffic = tester.getTopLeft(
      find.text('Verkehrsmeldungen (Internet)'),
    );
    final recording = tester.getTopLeft(find.text('Fahrt aufzeichnen'));
    final zoom = tester.getTopLeft(find.text('Zoom beim Folgen'));
    expect(traffic.dy, lessThan(recording.dy));
    expect(recording.dy, lessThan(zoom.dy));
  });

  group('traffic from the internet (#179)', () {
    testWidgets('off at first, with who gets what', (tester) async {
      await _open(tester);

      expect(find.textContaining('Autobahn GmbH (ohne Konto)'), findsOneWidget);
      expect(
        tester.getSemantics(_traffic),
        matchesSemantics(
          label: 'Verkehrsmeldungen (Internet)',
          isButton: true,
          hasToggledState: true,
          isToggled: false,
          hasEnabledState: true,
          isEnabled: true,
          value:
              'Holt bei aktiver Route alle 5 Minuten Staus, Sperrungen und '
              'Baustellen von der Autobahn GmbH (ohne Konto). Nur dann '
              'verlässt eine Anfrage das Auto.',
        ),
      );
    });

    testWidgets('a tap turns it on for the map and the backend', (
      tester,
    ) async {
      final rig = await _open(tester);

      await tester.tap(_traffic);
      await tester.pumpAndSettle();

      expect(rig.traffic.enabled, isTrue);
      expect(rig.applied.last, isTrue);
      expect(rig.trafficStore.saves, [true]);
    });

    testWidgets('a save that fails goes back and says so', (tester) async {
      final rig = await _open(tester);
      rig.trafficStore.failSave = true;

      await tester.tap(_traffic);
      await tester.pumpAndSettle();

      expect(rig.traffic.enabled, isFalse);
      expect(find.text('Befehl fehlgeschlagen'), findsOneWidget);
      await tester.pump(const Duration(seconds: 5));
    });
  });

  group('recording the drive (#35)', () {
    testWidgets('off: nothing is written', (tester) async {
      await _open(tester);

      expect(find.text('Es wird nichts geschrieben.'), findsOneWidget);
    });

    testWidgets('a tap switches it; while it writes the file is named', (
      tester,
    ) async {
      final rig = await _open(tester);

      await tester.tap(_recording);
      await tester.pumpAndSettle();
      expect(rig.recording.switches, [true]);
      // On, but no file yet (the replay, or no position).
      expect(find.text('Es wird nichts geschrieben.'), findsOneWidget);

      rig.recording
        ..file = '/var/lib/carnine/tracks/2026-12-06_1043.nmea'
        ..notifyListeners();
      await tester.pumpAndSettle();
      expect(find.text('Schreibt in 2026-12-06_1043.nmea'), findsOneWidget);

      await tester.tap(_recording);
      await tester.pumpAndSettle();
      expect(rig.recording.switches, [true, false]);
    });

    testWidgets('on in the replay: says why nothing is written', (
      tester,
    ) async {
      final rig = await _open(
        tester,
        setUp: (rig) => rig.recording
          ..enabled = true
          ..replay = true,
      );

      expect(
        find.text(
          'Im Replay wird nichts aufgezeichnet, nur mit GPS-Empfänger.',
        ),
        findsOneWidget,
      );
      expect(find.text('Es wird nichts geschrieben.'), findsNothing);

      // Off, the replay does not matter.
      await tester.tap(_recording);
      await tester.pumpAndSettle();
      expect(rig.recording.enabled, isFalse);
      expect(find.text('Es wird nichts geschrieben.'), findsOneWidget);
    });

    testWidgets('without a recording folder it is grey and inert', (
      tester,
    ) async {
      final rig = await _open(
        tester,
        setUp: (rig) => rig.recording.available = false,
      );

      expect(
        find.text('Kein Aufzeichnungsordner eingerichtet.'),
        findsOneWidget,
      );
      await tester.tap(_recording);
      await tester.pumpAndSettle();
      expect(rig.recording.switches, isEmpty);
    });

    testWidgets('a switch the backend does not take says so, for a while', (
      tester,
    ) async {
      await _open(tester, setUp: (rig) => rig.recording.fail = true);

      await tester.tap(_recording);
      await tester.pumpAndSettle();

      expect(find.text('Befehl fehlgeschlagen'), findsOneWidget);
      await tester.pump(const Duration(seconds: 5));
      expect(find.text('Befehl fehlgeschlagen'), findsNothing);
    });
  });

  group('every language fits at 1024x600', () {
    for (final locale in AppLocalizations.supportedLocales) {
      testWidgets('${locale.languageCode}: the three blocks', (tester) async {
        final rig = await _open(
          tester,
          locale: locale,
          setUp: (rig) => rig.recording
            ..enabled = true
            ..file = '/var/lib/carnine/tracks/2026-12-06_1043.nmea',
        );
        expect(tester.takeException(), isNull);
        expect(rig.recording.enabled, isTrue);
      });
    }
  });
}
