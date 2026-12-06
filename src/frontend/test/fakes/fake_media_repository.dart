import 'dart:async';
import 'dart:typed_data';

import 'package:carnine_frontend/features/media/domain/media_backend_exception.dart';
import 'package:carnine_frontend/features/media/domain/media_repository.dart';
import 'package:carnine_frontend/features/media/domain/models/library_scan_event.dart';
import 'package:carnine_frontend/features/media/domain/models/audio_event.dart';
import 'package:carnine_frontend/features/media/domain/models/media_library_track.dart';
import 'package:carnine_frontend/features/media/domain/models/media_playlist.dart';
import 'package:carnine_frontend/features/media/domain/models/player_event_update.dart';
import 'package:carnine_frontend/features/media/domain/models/player_snapshot.dart';

/// Hand-written [MediaRepository] fake for widget/controller tests.
///
/// [commands] records every command call, in order, as a short string (e.g.
/// `'stop'`, `'play:/music/a.mp3'`, `'playPlaylist:3'`) so tests can assert
/// on call *order* - the thing that actually matters for the backend
/// quirks this repository's real implementation works around.
class FakeMediaRepository implements MediaRepository {
  List<MediaLibraryTrack> library = const [];
  List<MediaPlaylist> playlists = const [];
  final Map<int, MediaPlaylist> playlistDetails = {};

  final List<String> commands = [];

  int volumePercent = 100;
  final Map<int, Uint8List?> trackCoverArt = {};
  final Map<int, Uint8List?> playlistCoverArt = {};

  /// The track ids [getTrackCoverArt] was asked for, in order.
  final List<int> trackCoverArtRequests = [];

  /// When set, the next repository call throws this instead of succeeding.
  /// Cleared automatically after firing once.
  MediaBackendException? nextError;

  final StreamController<PlayerEventUpdate> playerEventsController =
      StreamController<PlayerEventUpdate>.broadcast();
  final StreamController<LibraryScanEvent> libraryEventsController =
      StreamController<LibraryScanEvent>.broadcast();
  final StreamController<LibraryScanEvent> rescanController =
      StreamController<LibraryScanEvent>.broadcast();
  final StreamController<LibraryScanEvent> importController =
      StreamController<LibraryScanEvent>.broadcast();
  final StreamController<AudioEvent> audioEventsController =
      StreamController<AudioEvent>.broadcast();

  int reconnectCallCount = 0;
  int disposeCallCount = 0;

  Future<void> _maybeThrow() async {
    final error = nextError;
    if (error != null) {
      nextError = null;
      throw error;
    }
  }

  @override
  List<MediaLibraryTrack> get cachedLibrary => List.unmodifiable(library);

  @override
  MediaLibraryTrack? trackForPath(String path) {
    for (final track in library) {
      if (track.path == path) {
        return track;
      }
    }
    return null;
  }

  @override
  MediaLibraryTrack? trackForId(int mediaId) {
    for (final track in library) {
      if (track.id == mediaId) {
        return track;
      }
    }
    return null;
  }

  bool _libraryLoadedOnce = false;

  @override
  Future<List<MediaLibraryTrack>> loadLibrary() async {
    await _maybeThrow();
    _libraryLoadedOnce = true;
    return cachedLibrary;
  }

  @override
  Future<List<MediaLibraryTrack>> search(String query) async {
    await _maybeThrow();
    if (query.isEmpty) {
      return cachedLibrary;
    }
    final lower = query.toLowerCase();
    return library
        .where(
          (track) =>
              track.title.toLowerCase().contains(lower) ||
              track.artist.toLowerCase().contains(lower),
        )
        .toList();
  }

  @override
  Future<void> ensureLibraryLoaded() async {
    if (!_libraryLoadedOnce) {
      await loadLibrary();
    }
  }

  @override
  Future<PlayerSnapshot> playerState() async {
    await _maybeThrow();
    return const PlayerSnapshot.stopped();
  }

  @override
  Future<void> startTrack(String mediaPath) async {
    commands.add('stop');
    await _maybeThrow();
    commands.add('play:$mediaPath');
    await _maybeThrow();
  }

  @override
  Future<void> resume() async {
    commands.add('play:');
    await _maybeThrow();
  }

  @override
  Future<void> pause() async {
    commands.add('pause');
    await _maybeThrow();
  }

  @override
  Future<void> stop() async {
    commands.add('stop');
    await _maybeThrow();
  }

  @override
  Future<void> next() async {
    commands.add('next');
    await _maybeThrow();
  }

  @override
  Future<void> previous() async {
    commands.add('previous');
    await _maybeThrow();
  }

  @override
  Future<void> seek(Duration delta) async {
    commands.add('seek:${delta.inMilliseconds}');
    await _maybeThrow();
  }

  @override
  Future<void> restartCurrentTrack() async {
    commands.add('restartCurrentTrack');
    await _maybeThrow();
  }

  @override
  Future<void> playQueueEntry(int index, {int? playlistId}) async {
    commands.add(
      playlistId == null
          ? 'playQueueEntry:$index'
          : 'playQueueEntry:$index@$playlistId',
    );
    await _maybeThrow();
  }

  @override
  Future<void> setRepeatMode(MediaRepeatMode mode) async {
    commands.add('setRepeatMode:${mode.name}');
    await _maybeThrow();
  }

  @override
  Future<void> setShuffleMode(bool enabled) async {
    commands.add('setShuffleMode:$enabled');
    await _maybeThrow();
  }

  @override
  Future<void> startPlaylist(int playlistId) async {
    commands.add('playPlaylist:$playlistId');
    await _maybeThrow();
    commands.add('play:');
    await _maybeThrow();
  }

  @override
  Stream<PlayerEventUpdate> playerEvents() => playerEventsController.stream;

  @override
  Stream<LibraryScanEvent> libraryEvents() => libraryEventsController.stream;

  @override
  Stream<AudioEvent> audioEvents() => audioEventsController.stream;

  @override
  Future<int> getVolume() async {
    await _maybeThrow();
    return volumePercent;
  }

  @override
  Future<int> setVolume(int percent) async {
    commands.add('setVolume:$percent');
    await _maybeThrow();
    volumePercent = percent.clamp(0, 100);
    return volumePercent;
  }

  @override
  Stream<LibraryScanEvent> rescan() => rescanController.stream;

  @override
  Stream<LibraryScanEvent> importMusicVolume(String sourcePath) =>
      importController.stream;

  @override
  Future<List<MediaPlaylist>> listPlaylists() async {
    await _maybeThrow();
    return List.unmodifiable(playlists);
  }

  @override
  Future<MediaPlaylist> getPlaylist(int playlistId) async {
    await _maybeThrow();
    final playlist = playlistDetails[playlistId];
    if (playlist == null) {
      throw const MediaBackendException(MediaErrorKind.notFound, 'not found');
    }
    return playlist;
  }

  /// Runs after the backend created the playlist but before the reply
  /// arrives, e.g. to deliver the `playlistCreated` event first.
  Future<void> Function(MediaPlaylist playlist)? beforeCreateReplies;

  @override
  Future<MediaPlaylist> createPlaylist(String name) async {
    await _maybeThrow();
    final playlist = MediaPlaylist(
      id: playlists.length + 1,
      name: name,
      entries: const [],
    );
    playlists = [...playlists, playlist];
    await beforeCreateReplies?.call(playlist);
    return playlist;
  }

  @override
  Future<MediaPlaylistEntry> addPlaylistEntry({
    required int playlistId,
    required int mediaId,
  }) async {
    await _maybeThrow();
    return MediaPlaylistEntry(
      id: 1,
      playlistId: playlistId,
      mediaId: mediaId,
      position: 0,
      track: trackForId(mediaId),
    );
  }

  @override
  Future<MediaPlaylist> renamePlaylist({
    required int playlistId,
    required String name,
  }) async {
    commands.add('renamePlaylist:$playlistId:$name');
    await _maybeThrow();
    if (!playlists.any((playlist) => playlist.id == playlistId)) {
      throw const MediaBackendException(MediaErrorKind.notFound, 'not found');
    }
    playlists = [
      for (final playlist in playlists)
        if (playlist.id == playlistId)
          MediaPlaylist(id: playlistId, name: name, entries: const [])
        else
          playlist,
    ];
    final detail = playlistDetails[playlistId];
    if (detail != null) {
      playlistDetails[playlistId] = MediaPlaylist(
        id: playlistId,
        name: name,
        entries: detail.entries,
        hasCoverArt: detail.hasCoverArt,
      );
    }
    return MediaPlaylist(id: playlistId, name: name, entries: const []);
  }

  @override
  Future<void> deletePlaylist(int playlistId) async {
    commands.add('deletePlaylist:$playlistId');
    await _maybeThrow();
    if (!playlists.any((playlist) => playlist.id == playlistId)) {
      throw const MediaBackendException(MediaErrorKind.notFound, 'not found');
    }
    playlists = playlists
        .where((playlist) => playlist.id != playlistId)
        .toList();
    playlistDetails.remove(playlistId);
  }

  @override
  Future<MediaPlaylist> removePlaylistEntry(int entryId) async {
    commands.add('removePlaylistEntry:$entryId');
    await _maybeThrow();
    for (final detail in playlistDetails.values) {
      if (!detail.entries.any((entry) => entry.id == entryId)) {
        continue;
      }
      final kept = detail.entries.where((entry) => entry.id != entryId);
      final renumbered = [
        for (final (index, entry) in kept.indexed)
          MediaPlaylistEntry(
            id: entry.id,
            playlistId: entry.playlistId,
            mediaId: entry.mediaId,
            position: index,
            track: entry.track,
          ),
      ];
      final updated = MediaPlaylist(
        id: detail.id,
        name: detail.name,
        entries: renumbered,
        hasCoverArt: detail.hasCoverArt,
      );
      playlistDetails[detail.id] = updated;
      return updated;
    }
    throw const MediaBackendException(MediaErrorKind.notFound, 'not found');
  }

  @override
  Future<Uint8List?> getTrackCoverArt(int mediaId) async {
    trackCoverArtRequests.add(mediaId);
    await _maybeThrow();
    return trackCoverArt[mediaId];
  }

  @override
  Future<Uint8List?> getPlaylistCoverArt(int playlistId) async {
    await _maybeThrow();
    return playlistCoverArt[playlistId];
  }

  /// What [checkAlive] does; the default answers at once.
  Future<void> Function() onCheckAlive = () async {};
  int checkAliveCallCount = 0;

  @override
  Future<void> checkAlive() {
    checkAliveCallCount++;
    return onCheckAlive();
  }

  @override
  Future<void> reconnect() async {
    reconnectCallCount++;
  }

  @override
  Future<void> dispose() async {
    disposeCallCount++;
    await playerEventsController.close();
    await libraryEventsController.close();
    await rescanController.close();
  }
}
