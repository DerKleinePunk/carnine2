import 'package:carnine_frontend/features/bluetooth/data/bluetooth_backend.dart';
import 'package:carnine_frontend/features/bluetooth/presentation/bluetooth_controller.dart';
import 'package:carnine_frontend/features/dashboard/presentation/widgets/home/music_tile.dart';
import 'package:carnine_frontend/features/media/data/proto_mappers.dart';
import 'package:carnine_frontend/features/media/domain/models/media_availability.dart';
import 'package:carnine_frontend/features/media/domain/models/media_library_track.dart';
import 'package:carnine_frontend/features/media/domain/models/player_event_update.dart';
import 'package:carnine_frontend/features/media/domain/models/player_snapshot.dart';
import 'package:carnine_frontend/features/media/presentation/media_controller.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/player/control_button.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/player/play_pause_button.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/player/track_info.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:carnine_frontend/lib/carnine.pb.dart' as pb;
import 'package:fake_async/fake_async.dart';
import 'package:flutter/material.dart';
import 'package:flutter_localizations/flutter_localizations.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../fakes/fake_bluetooth_backend.dart';
import '../../fakes/fake_media_repository.dart';
import '../../fakes/media_test_harness.dart';

const _phoneName = 'S23+ von Jonas';

const _ownTrack = MediaLibraryTrack(
  id: 1,
  sourceId: 1,
  path: '/music/a.mp3',
  title: 'Nachtfahrt',
  artist: 'Die Landstraße',
  duration: Duration(minutes: 4),
  availability: MediaAvailability.available,
);

const _phoneTrack = PhoneTrack(
  address: 'BC:F7:30:F5:10:61',
  title: 'Sommerhit',
  artist: 'Die Band',
  album: 'Sonnenseite',
  duration: Duration(minutes: 3),
  position: Duration(minutes: 1),
  status: 'paused',
);

const _connected = BluetoothStatus(
  enabled: true,
  available: true,
  connectedDevice: _phoneName,
);

const _disconnected = BluetoothStatus(enabled: true, available: true);

PlayerEventUpdate _snapshot(MediaSource source) => PlayerEventUpdate(
  kind: PlayerEventKind.snapshot,
  state: PlayerSnapshot(
    status: PlaybackStatus.paused,
    mediaPath: _ownTrack.path,
    position: const Duration(minutes: 2),
    source: source,
    phoneName: source == MediaSource.phone ? _phoneName : '',
  ),
  message: '',
);

/// The media feature and Bluetooth, as on the dashboard.
class _Rig {
  _Rig() {
    mediaRepository.library = const [_ownTrack];
    bluetoothBackend.track = _phoneTrack;
  }

  final mediaRepository = FakeMediaRepository();
  final bluetoothBackend = FakeBluetoothBackend();

  late final MediaController mediaController = MediaController(
    repository: mediaRepository,
    heartbeatInterval: null,
  );
  late final BluetoothController bluetoothController = BluetoothController(
    backend: bluetoothBackend,
  )..start();

  /// The phone connects and the backend makes it the source.
  Future<void> phonePlays(WidgetTester tester) async {
    bluetoothBackend.emit(
      BluetoothEventType.statusSnapshot,
      update: _connected,
    );
    await tester.pump();
    mediaRepository.playerEventsController.add(_snapshot(MediaSource.phone));
    await tester.pump();
    await tester.pump();
  }

  /// Ends the page first: the phone's ticker and the streams go with it.
  Future<void> dispose(WidgetTester tester) async {
    await tester.pumpWidget(const SizedBox.shrink());
    bluetoothController.dispose();
    mediaController.dispose();
  }
}

/// [text] in the player's title, artist and third line, not in the queue.
Finder _inPlayer(String text) =>
    find.descendant(of: find.byType(TrackInfo), matching: find.text(text));

void main() {
  group('the source in the player state (#284)', () {
    test('PLAYBACK_SOURCE_PHONE with its name', () {
      final state = snapshotFromProto(
        pb.PlayerState(
          status: 'paused',
          source: pb.PlaybackSource.PLAYBACK_SOURCE_PHONE,
          phoneName: _phoneName,
        ),
      );
      expect(state.source, MediaSource.phone);
      expect(state.phoneName, _phoneName);
    });

    test('without a source: the own music', () {
      final state = snapshotFromProto(pb.PlayerState(status: 'playing'));
      expect(state.source, MediaSource.library);
      expect(state.phoneName, isEmpty);
    });
  });

  group('the phone as a player (#284)', () {
    test('connecting reads its track, leaving forgets it', () async {
      final backend = FakeBluetoothBackend()..track = _phoneTrack;
      final controller = BluetoothController(backend: backend)..start();
      addTearDown(controller.dispose);
      final phone = controller.phone;

      backend.emit(BluetoothEventType.statusSnapshot, update: _connected);
      await Future<void>.delayed(Duration.zero);
      await Future<void>.delayed(Duration.zero);
      expect(phone.connected, isTrue);
      expect(phone.track.title, 'Sommerhit');

      backend.emit(
        BluetoothEventType.phoneTrackChanged,
        track: const PhoneTrack(title: 'Nächster', status: 'playing'),
      );
      await Future<void>.delayed(Duration.zero);
      expect(phone.track.title, 'Nächster');
      expect(phone.isPlaying, isTrue);

      backend.emit(
        BluetoothEventType.deviceDisconnected,
        update: _disconnected,
      );
      await Future<void>.delayed(Duration.zero);
      expect(phone.connected, isFalse);
      expect(phone.track.title, isEmpty);
    });

    test('while it plays, the position runs on up to the length', () {
      fakeAsync((async) {
        final backend = FakeBluetoothBackend();
        final controller = BluetoothController(backend: backend)..start();
        final phone = controller.phone;
        backend.emit(BluetoothEventType.statusSnapshot, update: _connected);
        backend.emit(
          BluetoothEventType.phoneTrackChanged,
          track: const PhoneTrack(
            title: 'Sommerhit',
            duration: Duration(minutes: 3),
            position: Duration(minutes: 1),
            status: 'playing',
          ),
        );
        async.flushMicrotasks();

        async.elapse(const Duration(seconds: 30));
        expect(phone.position, const Duration(minutes: 1, seconds: 30));
        expect(phone.progress, closeTo(0.5, 0.001));

        async.elapse(const Duration(minutes: 5));
        expect(phone.position, const Duration(minutes: 3));

        backend.emit(
          BluetoothEventType.phoneTrackChanged,
          track: const PhoneTrack(
            title: 'Sommerhit',
            duration: Duration(minutes: 3),
            position: Duration(minutes: 2),
            status: 'paused',
          ),
        );
        async.flushMicrotasks();
        async.elapse(const Duration(seconds: 30));
        expect(phone.position, const Duration(minutes: 2));
        controller.dispose();
      });
    });

    test('the buttons go to the phone; a failure says so for a while', () {
      fakeAsync((async) {
        final backend = FakeBluetoothBackend();
        final controller = BluetoothController(backend: backend)..start();
        final phone = controller.phone;

        phone.togglePlayPause();
        async.flushMicrotasks();
        phone.next();
        async.flushMicrotasks();
        phone.previous();
        async.flushMicrotasks();
        expect(backend.commands, [
          PhoneCommand.play,
          PhoneCommand.next,
          PhoneCommand.previous,
        ]);

        backend.error = StateError('no AVRCP');
        phone.next();
        async.flushMicrotasks();
        expect(phone.errorKey, AppTextKey.mediaCommandFailed);
        async.elapse(const Duration(seconds: 5));
        expect(phone.errorKey, isNull);
        controller.dispose();
      });
    });
  });

  group('the media page with the phone as source (#284)', () {
    testWidgets('shows the phone, its track and only its buttons', (
      tester,
    ) async {
      setUpMediaView(tester);
      final rig = _Rig();
      await tester.pumpWidget(
        mediaHarness(rig.mediaController, phone: rig.bluetoothController.phone),
      );
      await tester.pump();
      await rig.phonePlays(tester);

      expect(find.byKey(const ValueKey('phone-album-art')), findsOneWidget);
      expect(_inPlayer('Sommerhit'), findsOneWidget);
      expect(find.text('Die Band'), findsOneWidget);
      expect(find.text('Handy (S23+ von Jonas) · Sonnenseite'), findsOneWidget);
      expect(find.byKey(const ValueKey('phone-controls')), findsOneWidget);
      expect(find.byIcon(Icons.shuffle), findsNothing);
      expect(find.byIcon(Icons.repeat), findsNothing);
      expect(find.byIcon(Icons.replay_30), findsNothing);
      expect(find.byKey(const ValueKey('queue-phone-source')), findsOneWidget);
      expect(find.text('Nachtfahrt'), findsNothing);

      await tester.tap(
        find.descendant(
          of: find.byKey(const ValueKey('phone-controls')),
          matching: find.byType(PlayPauseButton),
        ),
      );
      await tester.pump();
      await tester.tap(
        find
            .descendant(
              of: find.byKey(const ValueKey('phone-controls')),
              matching: find.byType(ControlButton),
            )
            .last,
      );
      await tester.pump();
      expect(rig.bluetoothBackend.commands, [
        PhoneCommand.play,
        PhoneCommand.next,
      ]);
      expect(
        rig.mediaRepository.commands,
        isNot(contains('resume')),
        reason: 'the own music is not touched',
      );

      await rig.dispose(tester);
    });

    testWidgets('the phone disconnects: back to the own music at once', (
      tester,
    ) async {
      setUpMediaView(tester);
      final rig = _Rig();
      await tester.pumpWidget(
        mediaHarness(rig.mediaController, phone: rig.bluetoothController.phone),
      );
      await tester.pump();
      await rig.phonePlays(tester);
      expect(_inPlayer('Sommerhit'), findsOneWidget);

      // Only Bluetooth says so; the backend's snapshot has not come yet.
      rig.bluetoothBackend.emit(
        BluetoothEventType.deviceDisconnected,
        update: _disconnected,
      );
      await tester.pump();
      await tester.pump();

      expect(find.byKey(const ValueKey('phone-album-art')), findsNothing);
      expect(find.byKey(const ValueKey('phone-controls')), findsNothing);
      expect(find.byKey(const ValueKey('queue-phone-source')), findsNothing);
      expect(find.text('Nachtfahrt'), findsWidgets);
      expect(find.byIcon(Icons.shuffle), findsOneWidget);

      await rig.dispose(tester);
    });

    testWidgets('the backend takes the own music back: the player follows', (
      tester,
    ) async {
      setUpMediaView(tester);
      final rig = _Rig();
      await tester.pumpWidget(
        mediaHarness(rig.mediaController, phone: rig.bluetoothController.phone),
      );
      await tester.pump();
      await rig.phonePlays(tester);

      rig.mediaRepository.playerEventsController.add(
        _snapshot(MediaSource.library),
      );
      await tester.pump();
      await tester.pump();

      expect(find.byKey(const ValueKey('phone-controls')), findsNothing);
      expect(find.text('Nachtfahrt'), findsWidgets);

      await rig.dispose(tester);
    });

    testWidgets('connected, but the backend plays the own music: own player', (
      tester,
    ) async {
      setUpMediaView(tester);
      final rig = _Rig();
      await tester.pumpWidget(
        mediaHarness(rig.mediaController, phone: rig.bluetoothController.phone),
      );
      await tester.pump();
      rig.bluetoothBackend.emit(
        BluetoothEventType.statusSnapshot,
        update: _connected,
      );
      rig.mediaRepository.playerEventsController.add(
        _snapshot(MediaSource.library),
      );
      await tester.pump();
      await tester.pump();

      expect(find.byKey(const ValueKey('phone-controls')), findsNothing);
      expect(find.text('Nachtfahrt'), findsWidgets);

      await rig.dispose(tester);
    });
  });

  group('the music tile of the start page with the phone (#284)', () {
    Widget tile(_Rig rig, {Locale locale = const Locale('de')}) => MaterialApp(
      locale: locale,
      supportedLocales: AppLocalizations.supportedLocales,
      localizationsDelegates: const [
        AppLocalizations.delegate,
        GlobalMaterialLocalizations.delegate,
        GlobalWidgetsLocalizations.delegate,
        GlobalCupertinoLocalizations.delegate,
      ],
      home: Scaffold(
        body: Center(
          child: SizedBox(
            width: 420,
            height: 260,
            child: MusicTile(
              controller: rig.mediaController,
              phone: rig.bluetoothController.phone,
              onTap: () {},
            ),
          ),
        ),
      ),
    );

    Future<_Rig> pumpTile(WidgetTester tester) async {
      final rig = _Rig();
      await rig.mediaController.start();
      await tester.pumpWidget(tile(rig));
      await tester.pump();
      return rig;
    }

    testWidgets('shows the phone and sends its buttons there', (tester) async {
      final rig = await pumpTile(tester);
      await rig.phonePlays(tester);

      expect(find.byKey(const ValueKey('music-tile-phone')), findsOneWidget);
      expect(find.text('Sommerhit'), findsOneWidget);
      expect(find.text('Die Band'), findsOneWidget);

      await tester.tap(find.byType(PlayPauseButton));
      await tester.pump();
      await tester.tap(find.byType(ControlButton).first);
      await tester.pump();
      expect(rig.bluetoothBackend.commands, [
        PhoneCommand.play,
        PhoneCommand.previous,
      ]);

      await rig.dispose(tester);
    });

    testWidgets('without an artist it names the phone', (tester) async {
      final rig = await pumpTile(tester);
      rig.bluetoothBackend.track = const PhoneTrack(title: 'Podcast');
      await rig.phonePlays(tester);

      expect(find.text('Handy (S23+ von Jonas)'), findsOneWidget);

      await rig.dispose(tester);
    });

    testWidgets('the phone disconnects: back to the own music at once', (
      tester,
    ) async {
      final rig = await pumpTile(tester);
      await rig.phonePlays(tester);
      expect(find.text('Sommerhit'), findsOneWidget);

      rig.bluetoothBackend.emit(
        BluetoothEventType.deviceDisconnected,
        update: _disconnected,
      );
      await tester.pump();
      await tester.pump();

      expect(find.byKey(const ValueKey('music-tile-phone')), findsNothing);
      expect(find.text('Nachtfahrt'), findsOneWidget);

      await rig.dispose(tester);
    });

    test('every language names the phone in its own words', () {
      final german = AppLocalizations(const Locale('de'));
      for (final locale in AppLocalizations.supportedLocales) {
        final l10n = AppLocalizations(locale);
        for (final key in [
          AppTextKey.mediaPhone,
          AppTextKey.mediaPhoneSource,
        ]) {
          expect(l10n.hasOwnText(key), isTrue, reason: '$locale ${key.name}');
        }
        expect(l10n.mediaPhoneSource('X'), contains('X'), reason: '$locale');
      }
      expect(german.mediaPhoneSource(''), 'Handy');
    });
  });
}
