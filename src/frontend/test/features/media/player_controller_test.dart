import 'dart:typed_data';

import 'package:carnine_frontend/features/media/domain/media_backend_exception.dart';
import 'package:carnine_frontend/features/media/domain/models/media_availability.dart';
import 'package:carnine_frontend/features/media/domain/models/media_library_track.dart';
import 'package:carnine_frontend/features/media/domain/models/media_playlist.dart';
import 'package:carnine_frontend/features/media/domain/models/media_queue.dart';
import 'package:carnine_frontend/features/media/domain/models/player_event_update.dart';
import 'package:carnine_frontend/features/media/domain/models/player_snapshot.dart';
import 'package:carnine_frontend/features/media/presentation/player_controller.dart';
import 'package:carnine_frontend/l10n/app_localizations.dart';
import 'package:fake_async/fake_async.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../fakes/fake_media_repository.dart';

const _trackA = MediaLibraryTrack(
  id: 1,
  sourceId: 1,
  path: '/music/a.mp3',
  title: 'A',
  artist: 'Artist A',
  duration: Duration(minutes: 5),
  availability: MediaAvailability.available,
);

const _trackB = MediaLibraryTrack(
  id: 2,
  sourceId: 1,
  path: '/music/b.mp3',
  title: 'B',
  artist: 'Artist B',
  duration: Duration(minutes: 4),
  availability: MediaAvailability.available,
);

const _trackMissing = MediaLibraryTrack(
  id: 3,
  sourceId: 1,
  path: '/music/missing.mp3',
  title: 'Missing',
  artist: 'Artist C',
  duration: Duration(minutes: 3),
  availability: MediaAvailability.missing,
);

const _trackWithCover = MediaLibraryTrack(
  id: 4,
  sourceId: 1,
  path: '/music/cover.mp3',
  title: 'Cover',
  artist: 'Artist D',
  duration: Duration(minutes: 3),
  availability: MediaAvailability.available,
  hasCoverArt: true,
);

void main() {
  late FakeMediaRepository repository;
  late PlayerController controller;

  setUp(() {
    repository = FakeMediaRepository()
      ..library = const [_trackA, _trackB, _trackMissing, _trackWithCover];
    controller = PlayerController(repository: repository);
  });

  tearDown(() {
    controller.dispose();
  });

  test('snapshot event seeds status, position and the current track', () async {
    await controller.start();

    repository.playerEventsController.add(
      PlayerEventUpdate(
        kind: PlayerEventKind.snapshot,
        state: const PlayerSnapshot(
          status: PlaybackStatus.paused,
          mediaPath: '/music/a.mp3',
          position: Duration(seconds: 30),
        ),
        message: 'current player state',
      ),
    );
    await Future<void>.delayed(Duration.zero);

    expect(controller.status, PlaybackStatus.paused);
    expect(controller.currentTrack?.title, 'A');
    expect(controller.position, const Duration(seconds: 30));
  });

  test(
    'a position_changed event corrects the anchor instead of adding to it',
    () {
      fakeAsync((async) {
        controller.start();
        async.flushMicrotasks();

        repository.playerEventsController.add(
          PlayerEventUpdate(
            kind: PlayerEventKind.playbackStarted,
            state: const PlayerSnapshot(
              status: PlaybackStatus.playing,
              mediaPath: '/music/a.mp3',
              position: Duration.zero,
            ),
            message: 'playback started',
          ),
        );
        async.flushMicrotasks();

        async.elapse(const Duration(seconds: 1));
        expect(controller.position, const Duration(seconds: 1));

        // The backend reports position_changed once per second, always
        // wall-clock authoritative. If the local ticker were also
        // accumulating, this would land on 2s instead of 1s.
        repository.playerEventsController.add(
          PlayerEventUpdate(
            kind: PlayerEventKind.positionChanged,
            state: const PlayerSnapshot(
              status: PlaybackStatus.playing,
              mediaPath: '/music/a.mp3',
              position: Duration(seconds: 1),
            ),
            message: 'playback position updated',
          ),
        );
        async.flushMicrotasks();

        expect(controller.position, const Duration(seconds: 1));
      });
    },
  );

  test('position clamps at the known track duration', () {
    fakeAsync((async) {
      controller.start();
      async.flushMicrotasks();

      repository.playerEventsController.add(
        PlayerEventUpdate(
          kind: PlayerEventKind.playbackStarted,
          state: const PlayerSnapshot(
            status: PlaybackStatus.playing,
            mediaPath: '/music/a.mp3',
            // Already past the track's 5 minute duration - the backend
            // never notices end-of-track (finding 0.4 in the plan).
            position: Duration(minutes: 6),
          ),
          message: 'playback started',
        ),
      );
      async.flushMicrotasks();
      async.elapse(const Duration(seconds: 1));

      expect(controller.position, const Duration(minutes: 5));
    });
  });

  test('ticker stops on paused', () {
    fakeAsync((async) {
      controller.start();
      async.flushMicrotasks();

      repository.playerEventsController.add(
        PlayerEventUpdate(
          kind: PlayerEventKind.playbackStarted,
          state: const PlayerSnapshot(
            status: PlaybackStatus.playing,
            mediaPath: '/music/a.mp3',
            position: Duration.zero,
          ),
          message: 'playback started',
        ),
      );
      async.flushMicrotasks();

      repository.playerEventsController.add(
        PlayerEventUpdate(
          kind: PlayerEventKind.paused,
          state: const PlayerSnapshot(
            status: PlaybackStatus.paused,
            mediaPath: '/music/a.mp3',
            position: Duration(seconds: 2),
          ),
          message: 'playback paused',
        ),
      );
      async.flushMicrotasks();

      final pausedPosition = controller.position;
      async.elapse(const Duration(seconds: 5));

      expect(controller.position, pausedPosition);
      expect(controller.isPlaying, isFalse);
    });
  });

  test('a stopped event keeps the current track sticky', () async {
    await controller.start();

    repository.playerEventsController.add(
      PlayerEventUpdate(
        kind: PlayerEventKind.snapshot,
        state: const PlayerSnapshot(
          status: PlaybackStatus.playing,
          mediaPath: '/music/a.mp3',
          position: Duration(seconds: 10),
        ),
        message: 'snapshot',
      ),
    );
    await Future<void>.delayed(Duration.zero);
    expect(controller.currentTrack?.title, 'A');

    repository.playerEventsController.add(
      const PlayerEventUpdate(
        kind: PlayerEventKind.stopped,
        state: null,
        message: 'stopped',
      ),
    );
    await Future<void>.delayed(Duration.zero);

    expect(controller.status, PlaybackStatus.stopped);
    expect(
      controller.currentTrack?.title,
      'A',
      reason: 'track should stay sticky after stop',
    );
    expect(controller.position, Duration.zero);
  });

  test('a finished queue stops the player instead of being ignored', () async {
    await controller.start();

    repository.playerEventsController.add(
      PlayerEventUpdate(
        kind: PlayerEventKind.playbackStarted,
        state: const PlayerSnapshot(
          status: PlaybackStatus.playing,
          mediaPath: '/music/a.mp3',
          position: Duration(seconds: 10),
        ),
        message: 'started',
      ),
    );
    await Future<void>.delayed(Duration.zero);
    expect(controller.status, PlaybackStatus.playing);

    // What the backend sends when the last track of a queue ran out. It used
    // to land in the unknown branch, leaving the UI on "playing" forever.
    repository.playerEventsController.add(
      const PlayerEventUpdate(
        kind: PlayerEventKind.queueFinished,
        state: null,
        message: 'playlist finished',
      ),
    );
    await Future<void>.delayed(Duration.zero);

    expect(controller.status, PlaybackStatus.stopped);
  });

  test('playTrack on an unplayable track sends no command', () async {
    await controller.start();

    await controller.playTrack(_trackMissing);

    expect(repository.commands, isEmpty);
  });

  test('playTrack issues stop then play, in order', () async {
    await controller.start();

    await controller.playTrack(_trackA);

    expect(repository.commands, ['stop', 'play:/music/a.mp3']);
  });

  test(
    'playPlaylist issues playPlaylist then an empty play, in order',
    () async {
      await controller.start();
      const playlist = MediaPlaylist(id: 5, name: 'Drive', entries: []);

      final started = await controller.playPlaylist(playlist, [_trackA]);

      expect(repository.commands, ['playPlaylist:5', 'play:']);
      expect(started, isTrue);
    },
  );

  test('playPlaylist returns false and issues no command for an empty '
      'playlist', () async {
    await controller.start();
    const playlist = MediaPlaylist(id: 5, name: 'Drive', entries: []);

    final started = await controller.playPlaylist(playlist, const []);

    expect(started, isFalse);
    expect(repository.commands, isEmpty);
  });

  test('playPlaylist returns false when the backend call fails', () async {
    await controller.start();
    const playlist = MediaPlaylist(id: 5, name: 'Drive', entries: []);
    repository.nextError = const MediaBackendException(
      MediaErrorKind.unknown,
      'boom',
    );

    final started = await controller.playPlaylist(playlist, [_trackA]);

    expect(started, isFalse);
  });

  test('playQueueEntry sends the selected queue index', () async {
    await controller.start();
    const playlist = MediaPlaylist(id: 5, name: 'Drive', entries: []);

    await controller.playPlaylist(playlist, [_trackA, _trackB]);
    await controller.playQueueEntry(1);

    expect(repository.commands, [
      'playPlaylist:5',
      'play:',
      // With the playlist the list shows, so the backend can refuse an
      // index from a list that no longer plays (#252).
      'playQueueEntry:1@5',
    ]);
  });

  test('playQueueEntry ignores invalid indices', () async {
    await controller.start();
    const playlist = MediaPlaylist(id: 5, name: 'Drive', entries: []);

    await controller.playPlaylist(playlist, [_trackA]);
    await controller.playQueueEntry(1);

    expect(repository.commands, ['playPlaylist:5', 'play:']);
  });

  test(
    'a precondition error on next() shows a hint but does not report offline',
    () async {
      var offlineReported = false;
      final controllerWithCallback = PlayerController(
        repository: repository,
        onStreamFailure: (_) => offlineReported = true,
      );
      await controllerWithCallback.start();

      const playlist = MediaPlaylist(id: 5, name: 'Drive', entries: []);
      await controllerWithCallback.playPlaylist(playlist, [_trackA, _trackB]);
      // Put the player at the first of two tracks, so canGoNext is true and
      // next() actually attempts the call.
      repository.playerEventsController.add(
        PlayerEventUpdate(
          kind: PlayerEventKind.playbackStarted,
          state: const PlayerSnapshot(
            status: PlaybackStatus.playing,
            mediaPath: '/music/a.mp3',
            position: Duration.zero,
            playlistId: 5,
          ),
          message: 'playback started',
        ),
      );
      await Future<void>.delayed(Duration.zero);
      expect(controllerWithCallback.canGoNext, isTrue);

      repository.nextError = const MediaBackendException(
        MediaErrorKind.precondition,
        'queue end',
      );
      await controllerWithCallback.next();

      expect(
        controllerWithCallback.transientMessageKey,
        AppTextKey.mediaNoAdjacentTrack,
      );
      expect(offlineReported, isFalse);

      controllerWithCallback.dispose();
    },
  );

  test('a slow command (deadlineExceeded -> unknown) shows a hint but does '
      'not report offline or tear down the channel', () async {
    var offlineReported = false;
    final controllerWithCallback = PlayerController(
      repository: repository,
      onStreamFailure: (_) => offlineReported = true,
    );
    await controllerWithCallback.start();

    // Simulates Stop/Next/Previous outliving the client's call deadline
    // while the backend is still waiting for external audio processes to
    // exit (e.g. under WSL) - the connection itself is fine.
    repository.nextError = const MediaBackendException(
      MediaErrorKind.unknown,
      'slow',
    );
    await controllerWithCallback.playTrack(_trackA);

    expect(
      controllerWithCallback.transientMessageKey,
      AppTextKey.mediaCommandFailed,
    );
    expect(offlineReported, isFalse);

    controllerWithCallback.dispose();
  });

  test('a rejected play (e.g. no audio output, #55) reads "command failed", '
      'not "no further track"', () async {
    await controller.start();
    repository.nextError = const MediaBackendException(
      MediaErrorKind.precondition,
      'no audio output available',
    );

    await controller.playTrack(_trackA);

    expect(controller.transientMessageKey, AppTextKey.mediaCommandFailed);
  });

  test('the message of a failed command clears itself after a few seconds '
      '(#32)', () {
    fakeAsync((async) {
      controller.start();
      async.flushMicrotasks();
      repository.nextError = const MediaBackendException(
        MediaErrorKind.unknown,
        'slow',
      );
      controller.playTrack(_trackA);
      async.flushMicrotasks();
      expect(controller.transientMessageKey, AppTextKey.mediaCommandFailed);

      async.elapse(
        PlayerController.transientMessageDuration -
            const Duration(milliseconds: 100),
      );
      expect(controller.transientMessageKey, isNotNull);
      async.elapse(const Duration(milliseconds: 200));

      expect(controller.transientMessageKey, isNull);
    });
  });

  test('dismissing the message early leaves no timer behind', () {
    fakeAsync((async) {
      controller.start();
      async.flushMicrotasks();
      repository.nextError = const MediaBackendException(
        MediaErrorKind.unknown,
        'slow',
      );
      controller.playTrack(_trackA);
      async.flushMicrotasks();

      controller.dismissTransientMessage();

      expect(controller.transientMessageKey, isNull);
      expect(
        async.pendingTimers.where(
          (timer) =>
              timer.duration == PlayerController.transientMessageDuration,
        ),
        isEmpty,
      );
    });
  });

  test('toggleShuffle flips optimistically and calls SetShuffleMode', () async {
    expect(controller.shuffleEnabled, isFalse);

    await controller.toggleShuffle();

    expect(controller.shuffleEnabled, isTrue);
    expect(repository.commands, contains('setShuffleMode:true'));

    await controller.toggleShuffle();

    expect(controller.shuffleEnabled, isFalse);
    expect(repository.commands, contains('setShuffleMode:false'));
  });

  test('cycleRepeat cycles off -> queue -> track -> off', () async {
    expect(controller.repeatMode, MediaRepeatMode.off);

    await controller.cycleRepeat();
    expect(controller.repeatMode, MediaRepeatMode.queue);
    expect(repository.commands, contains('setRepeatMode:queue'));

    await controller.cycleRepeat();
    expect(controller.repeatMode, MediaRepeatMode.track);
    expect(repository.commands, contains('setRepeatMode:track'));

    await controller.cycleRepeat();
    expect(controller.repeatMode, MediaRepeatMode.off);
    expect(repository.commands, contains('setRepeatMode:off'));
  });

  test(
    'canGoNext at the last linear queue track opens up with repeat',
    () async {
      await controller.start();
      const playlist = MediaPlaylist(id: 5, name: 'Drive', entries: []);
      await controller.playPlaylist(playlist, [_trackA, _trackB]);
      repository.playerEventsController.add(
        PlayerEventUpdate(
          kind: PlayerEventKind.playbackStarted,
          state: const PlayerSnapshot(
            status: PlaybackStatus.playing,
            mediaPath: '/music/b.mp3',
            position: Duration.zero,
          ),
          message: 'playback started',
        ),
      );
      await Future<void>.delayed(Duration.zero);

      expect(controller.canGoNext, isFalse);

      await controller.cycleRepeat();
      expect(controller.repeatMode, MediaRepeatMode.queue);
      expect(controller.canGoNext, isTrue);

      await controller.cycleRepeat();
      await controller.cycleRepeat();
      expect(controller.repeatMode, MediaRepeatMode.off);
      expect(controller.canGoNext, isFalse);
    },
  );

  test('with shuffle (repeat off), canGoNext only disables once every track in '
      'the queue has been played - not when the current track merely happens '
      'to be last in the original list order', () async {
    await controller.start();
    const playlist = MediaPlaylist(id: 5, name: 'Drive', entries: []);
    await controller.playPlaylist(playlist, [
      _trackA,
      _trackB,
      _trackWithCover,
    ]);
    repository.playerEventsController.add(
      PlayerEventUpdate(
        kind: PlayerEventKind.playbackStarted,
        state: const PlayerSnapshot(
          status: PlaybackStatus.playing,
          mediaPath: '/music/a.mp3',
          position: Duration.zero,
          playlistId: 5,
        ),
        message: 'playback started',
      ),
    );
    await Future<void>.delayed(Duration.zero);

    // Turning shuffle on pins a fresh bag at the current track (mirrors
    // `media_player.rs` `reshuffle_from_current`) - 2 more steps available
    // in a 3-track queue, regardless of linear position.
    await controller.toggleShuffle();
    expect(controller.canGoNext, isTrue);

    // The shuffle order lands on the track that is last in the *original*
    // list (`_trackWithCover`, index 2) after just one step - this used to
    // wrongly disable Next because it compared against the linear index
    // instead of counting shuffle steps.
    repository.playerEventsController.add(
      PlayerEventUpdate(
        kind: PlayerEventKind.trackChanged,
        state: const PlayerSnapshot(
          status: PlaybackStatus.playing,
          mediaPath: '/music/cover.mp3',
          position: Duration.zero,
          playlistId: 5,
          shuffleEnabled: true,
        ),
        message: 'track changed',
      ),
    );
    await Future<void>.delayed(Duration.zero);
    expect(
      controller.canGoNext,
      isTrue,
      reason: 'only 2 of 3 tracks played so far',
    );

    // The final (third) track of the bag - now Next is exhausted.
    repository.playerEventsController.add(
      PlayerEventUpdate(
        kind: PlayerEventKind.trackChanged,
        state: const PlayerSnapshot(
          status: PlaybackStatus.playing,
          mediaPath: '/music/b.mp3',
          position: Duration.zero,
          playlistId: 5,
          shuffleEnabled: true,
        ),
        message: 'track changed',
      ),
    );
    await Future<void>.delayed(Duration.zero);
    expect(controller.canGoNext, isFalse);
  });

  test('previous() during shuffle steps the bag position back', () async {
    await controller.start();
    const playlist = MediaPlaylist(id: 5, name: 'Drive', entries: []);
    await controller.playPlaylist(playlist, [_trackA, _trackB]);
    repository.playerEventsController.add(
      PlayerEventUpdate(
        kind: PlayerEventKind.playbackStarted,
        state: const PlayerSnapshot(
          status: PlaybackStatus.playing,
          mediaPath: '/music/a.mp3',
          position: Duration.zero,
          playlistId: 5,
        ),
        message: 'playback started',
      ),
    );
    await Future<void>.delayed(Duration.zero);
    await controller.toggleShuffle();

    repository.playerEventsController.add(
      PlayerEventUpdate(
        kind: PlayerEventKind.trackChanged,
        state: const PlayerSnapshot(
          status: PlaybackStatus.playing,
          mediaPath: '/music/b.mp3',
          position: Duration.zero,
          playlistId: 5,
          shuffleEnabled: true,
        ),
        message: 'track changed',
      ),
    );
    await Future<void>.delayed(Duration.zero);
    expect(controller.canGoNext, isFalse, reason: '2-track bag exhausted');

    // previous() only calls the backend's Previous (instead of restarting
    // the current track) within the first 3s of playback - position is
    // still zero here, so this takes that branch.
    await controller.previous();
    repository.playerEventsController.add(
      PlayerEventUpdate(
        kind: PlayerEventKind.trackChanged,
        state: const PlayerSnapshot(
          status: PlaybackStatus.playing,
          mediaPath: '/music/a.mp3',
          position: Duration.zero,
          playlistId: 5,
          shuffleEnabled: true,
        ),
        message: 'track changed',
      ),
    );
    await Future<void>.delayed(Duration.zero);

    expect(
      controller.canGoNext,
      isTrue,
      reason: 'stepping back into the bag frees up a step forward again',
    );
  });

  test(
    'a snapshot reconciles repeat/shuffle with the backend-reported state',
    () async {
      await controller.start();
      // Simulates a locally-optimistic toggle that the backend then overrides
      // (e.g. another client changed it, or the command actually failed
      // server-side) - the next snapshot is always the source of truth.
      await controller.toggleShuffle();
      expect(controller.shuffleEnabled, isTrue);

      repository.playerEventsController.add(
        PlayerEventUpdate(
          kind: PlayerEventKind.snapshot,
          state: const PlayerSnapshot(
            status: PlaybackStatus.stopped,
            mediaPath: '',
            position: Duration.zero,
            repeatMode: MediaRepeatMode.track,
            shuffleEnabled: false,
          ),
          message: 'snapshot',
        ),
      );
      await Future<void>.delayed(Duration.zero);

      expect(controller.shuffleEnabled, isFalse);
      expect(controller.repeatMode, MediaRepeatMode.track);
    },
  );

  test('cover art is fetched once for a track that has one', () async {
    repository.trackCoverArt[_trackWithCover.id] = Uint8List.fromList([1, 2]);
    await controller.start();

    repository.playerEventsController.add(
      PlayerEventUpdate(
        kind: PlayerEventKind.snapshot,
        state: const PlayerSnapshot(
          status: PlaybackStatus.playing,
          mediaPath: '/music/cover.mp3',
          position: Duration.zero,
        ),
        message: 'snapshot',
      ),
    );
    await Future<void>.delayed(Duration.zero);
    await Future<void>.delayed(Duration.zero);

    expect(controller.currentTrackCoverArt, [1, 2]);
  });

  // On jeep-pi the soak test of 2026-10-15 played 134 tracks, 101 with
  // cover art (16 MB together); the controller kept every one of them and the
  // frontend grew by that much over the day.
  group('cover art of many tracks', () {
    final tracks = [
      for (var i = 1; i <= 40; i++)
        MediaLibraryTrack(
          id: 100 + i,
          sourceId: 1,
          path: '/music/t$i.mp3',
          title: 'Titel $i',
          artist: 'Artist',
          duration: const Duration(minutes: 4),
          availability: MediaAvailability.available,
          hasCoverArt: true,
        ),
    ];

    Future<void> play(MediaLibraryTrack track) async {
      repository.playerEventsController.add(
        PlayerEventUpdate(
          kind: PlayerEventKind.playbackStarted,
          state: PlayerSnapshot(
            status: PlaybackStatus.playing,
            mediaPath: track.path,
            position: Duration.zero,
          ),
          message: 'playback started',
        ),
      );
      await Future<void>.delayed(Duration.zero);
      await Future<void>.delayed(Duration.zero);
    }

    setUp(() {
      repository.library = tracks;
      for (final track in tracks) {
        repository.trackCoverArt[track.id] = Uint8List.fromList([track.id]);
      }
    });

    test('keep at most the limit, the current track always included', () async {
      await controller.start();

      for (final track in tracks) {
        await play(track);
        expect(controller.currentTrackCoverArt, [
          track.id,
        ], reason: track.title);
      }

      expect(
        controller.cachedCoverArtCount,
        lessThanOrEqualTo(PlayerController.coverArtCacheLimit),
      );
    });

    test('a track played again shortly after is not fetched again', () async {
      await controller.start();
      await play(tracks[0]);
      await play(tracks[1]);
      await play(tracks[0]);

      expect(repository.trackCoverArtRequests, [tracks[0].id, tracks[1].id]);
      expect(controller.currentTrackCoverArt, [tracks[0].id]);
    });

    test(
      'a track that dropped out is fetched again when it comes back',
      () async {
        await controller.start();
        for (final track in tracks) {
          await play(track);
        }
        repository.trackCoverArtRequests.clear();

        await play(tracks[0]);

        expect(repository.trackCoverArtRequests, [tracks[0].id]);
        expect(controller.currentTrackCoverArt, [tracks[0].id]);
      },
    );
  });

  test(
    'cover art is never fetched for a track that reports having none',
    () async {
      await controller.start();

      repository.playerEventsController.add(
        PlayerEventUpdate(
          kind: PlayerEventKind.snapshot,
          state: const PlayerSnapshot(
            status: PlaybackStatus.playing,
            mediaPath: '/music/a.mp3',
            position: Duration.zero,
          ),
          message: 'snapshot',
        ),
      );
      await Future<void>.delayed(Duration.zero);
      await Future<void>.delayed(Duration.zero);

      expect(controller.currentTrackCoverArt, isNull);
    },
  );

  group('"previous" on the first track (#33)', () {
    /// Starts [path] playing at [position], as the backend reports it.
    void playing(FakeAsync async, String path, {Duration? position}) {
      repository.playerEventsController.add(
        PlayerEventUpdate(
          kind: PlayerEventKind.playbackStarted,
          state: PlayerSnapshot(
            status: PlaybackStatus.playing,
            mediaPath: path,
            position: position ?? Duration.zero,
          ),
          message: 'playback started',
        ),
      );
      async.flushMicrotasks();
    }

    void startPlaylist(FakeAsync async) {
      controller.start();
      async.flushMicrotasks();
      controller.playPlaylist(
        const MediaPlaylist(id: 5, name: 'Drive', entries: []),
        [_trackA, _trackB],
      );
      async.flushMicrotasks();
      playing(async, '/music/a.mp3');
    }

    test('is locked below 3 s and restarts the track from then on', () {
      fakeAsync((async) {
        startPlaylist(async);
        var notified = 0;
        controller.addListener(() => notified++);
        expect(controller.canGoPrevious, isFalse);

        async.elapse(const Duration(seconds: 3));

        expect(controller.canGoPrevious, isTrue);
        expect(notified, greaterThan(0), reason: 'the button must rebuild');
        repository.commands.clear();
        controller.previous();
        async.flushMicrotasks();
        expect(repository.commands, ['restartCurrentTrack']);
      });
    });

    test('works for a single track from the library', () {
      fakeAsync((async) {
        controller.start();
        async.flushMicrotasks();
        controller.playTrack(_trackB);
        async.flushMicrotasks();
        playing(async, '/music/b.mp3');
        expect(controller.canGoPrevious, isFalse);

        async.elapse(const Duration(seconds: 10));

        expect(controller.canGoPrevious, isTrue);
        repository.commands.clear();
        controller.previous();
        async.flushMicrotasks();
        expect(repository.commands, ['restartCurrentTrack']);
      });
    });

    test('works on a paused track past 3 s', () {
      fakeAsync((async) {
        startPlaylist(async);
        repository.playerEventsController.add(
          PlayerEventUpdate(
            kind: PlayerEventKind.paused,
            state: const PlayerSnapshot(
              status: PlaybackStatus.paused,
              mediaPath: '/music/a.mp3',
              position: Duration(seconds: 10),
            ),
            message: 'playback paused',
          ),
        );
        async.flushMicrotasks();

        expect(controller.canGoPrevious, isTrue);
      });
    });

    test('below 3 s, repeat queue wraps and repeat track replays', () {
      fakeAsync((async) {
        startPlaylist(async);
        expect(controller.canGoPrevious, isFalse);

        controller.cycleRepeat();
        async.flushMicrotasks();
        expect(controller.repeatMode, MediaRepeatMode.queue);
        expect(controller.canGoPrevious, isTrue);
        repository.commands.clear();
        controller.previous();
        async.flushMicrotasks();
        expect(repository.commands, ['previous']);

        controller.cycleRepeat();
        async.flushMicrotasks();
        expect(controller.repeatMode, MediaRepeatMode.track);
        expect(controller.canGoPrevious, isTrue);
      });
    });

    test('below 3 s with shuffle, not at the start of the shuffled order', () {
      fakeAsync((async) {
        startPlaylist(async);
        controller.cycleRepeat();
        controller.toggleShuffle();
        async.flushMicrotasks();

        // Repeat queue does not wrap backwards through the shuffled order.
        expect(controller.canGoPrevious, isFalse);
      });
    });
  });

  group('the queue follows the backend (#252)', () {
    void report(String path, {int? playlistId}) {
      repository.playerEventsController.add(
        PlayerEventUpdate(
          kind: PlayerEventKind.trackChanged,
          state: PlayerSnapshot(
            status: PlaybackStatus.playing,
            mediaPath: path,
            position: Duration.zero,
            playlistId: playlistId,
          ),
          message: '',
        ),
      );
    }

    Future<void> playDrive() async {
      await controller.start();
      await controller.playPlaylist(
        const MediaPlaylist(id: 5, name: 'Drive', entries: []),
        [_trackA, _trackB],
      );
      report('/music/a.mp3', playlistId: 5);
      await Future<void>.delayed(Duration.zero);
    }

    test('a loose track after a playlist: the list shows just it', () async {
      await playDrive();
      expect(controller.queue.tracks, hasLength(2));

      report('/music/b.mp3');
      await Future<void>.delayed(Duration.zero);

      expect(controller.queue.origin, MediaQueueOrigin.singleTrack);
      expect(controller.queue.tracks, [_trackB]);
      expect(controller.queue.playlistId, isNull);
      expect(controller.activeQueueIndex, 0);
    });

    test(
      'a loose track the library does not know: the list is empty',
      () async {
        await playDrive();

        report('/elsewhere/x.mp3');
        await Future<void>.delayed(Duration.zero);

        expect(controller.queue.isEmpty, isTrue);
      },
    );

    test('a tap in the list of a loose track sends no playlist', () async {
      await controller.start();
      report('/music/b.mp3');
      await Future<void>.delayed(Duration.zero);

      await controller.playQueueEntry(0);

      expect(repository.commands, ['playQueueEntry:0']);
    });

    test(
      'a tap in a list that no longer plays reloads it, without a word',
      () async {
        await playDrive();
        // The backend's playlist 5 holds other tracks by now.
        repository.playlistDetails[5] = const MediaPlaylist(
          id: 5,
          name: 'Drive',
          entries: [
            MediaPlaylistEntry(
              id: 1,
              playlistId: 5,
              mediaId: 2,
              position: 0,
              track: _trackB,
            ),
          ],
        );
        repository.nextError = const MediaBackendException(
          MediaErrorKind.precondition,
          'the queue changed: playlist 5 no longer plays, reload the list',
        );

        await controller.playQueueEntry(1);
        await Future<void>.delayed(Duration.zero);

        expect(repository.commands.last, 'playQueueEntry:1@5');
        expect(controller.queue.tracks, [_trackB]);
        expect(controller.transientMessageKey, isNull);
      },
    );
  });

  group('play without a track (#252)', () {
    test('asks the backend; "nothing to play" is said', () async {
      await controller.start();
      repository.nextError = const MediaBackendException(
        MediaErrorKind.precondition,
        'nothing to play: choose a track or a playlist',
      );

      await controller.togglePlayPause();

      expect(repository.commands, ['play:']);
      expect(controller.transientMessageKey, AppTextKey.mediaNothingToPlay);
    });

    test('another refusal stays "command failed"', () async {
      await controller.start();
      repository.nextError = const MediaBackendException(
        MediaErrorKind.precondition,
        'no audio output',
      );

      await controller.togglePlayPause();

      expect(controller.transientMessageKey, AppTextKey.mediaCommandFailed);
    });
  });
}
