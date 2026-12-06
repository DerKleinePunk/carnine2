import 'dart:typed_data';

import 'package:carnine_frontend/features/media/domain/models/library_scan_event.dart';
import 'package:carnine_frontend/features/media/domain/models/audio_event.dart';
import 'package:carnine_frontend/features/media/domain/models/media_library_track.dart';
import 'package:carnine_frontend/features/media/domain/models/media_playlist.dart';
import 'package:carnine_frontend/features/media/domain/models/player_event_update.dart';
import 'package:carnine_frontend/features/media/domain/models/player_snapshot.dart';

/// Contract controllers depend on for all media backend access.
///
/// No protobuf type appears in this interface - implementations translate to
/// and from the domain models so the presentation layer never touches gRPC.
/// All methods throw [MediaBackendException] on failure; they never rethrow
/// the underlying transport error.
abstract class MediaRepository {
  /// Loads the entire library via `SearchMedia("")` and replaces the cache.
  Future<List<MediaLibraryTrack>> loadLibrary();

  /// Searches the library and merges results into the cache.
  Future<List<MediaLibraryTrack>> search(String query);

  /// Loads the library if it has never been loaded yet.
  Future<void> ensureLibraryLoaded();

  /// Looks up a cached track by its backend media path, or `null`.
  MediaLibraryTrack? trackForPath(String path);

  /// Looks up a cached track by its backend media id, or `null`.
  MediaLibraryTrack? trackForId(int mediaId);

  /// The most recently loaded/searched library, unmodifiable.
  List<MediaLibraryTrack> get cachedLibrary;

  Future<PlayerSnapshot> playerState();

  /// Starts [mediaPath] as a new single-track queue.
  ///
  /// The backend's `Play` only resumes when something is already loaded, so
  /// this issues `Stop` first to guarantee the path is actually honoured.
  Future<void> startTrack(String mediaPath);

  /// Resumes the current queue (`Play` with an empty path).
  Future<void> resume();

  Future<void> pause();
  Future<void> stop();
  Future<void> next();
  Future<void> previous();

  /// Moves the current track by [delta] (`Seek`, relative to where the
  /// backend is now). The new position arrives on the player event stream.
  Future<void> seek(Duration delta);
  Future<void> restartCurrentTrack();
  Future<void> playQueueEntry(int index, {int? playlistId});

  /// Sets the active queue's repeat mode. The result reaches the UI through
  /// the next `PlayerState` on the player event stream, not this call's
  /// return value.
  Future<void> setRepeatMode(MediaRepeatMode mode);

  /// Toggles shuffle for the active queue, same reconciliation as
  /// [setRepeatMode].
  Future<void> setShuffleMode(bool enabled);

  /// Loads [playlistId] into the queue and starts playback.
  ///
  /// The backend's `PlayPlaylist` leaves playback paused and emits no event
  /// under the shipped `restore_paused` resume mode, so this follows up with
  /// `Play("")` to actually start audio and publish a `playback_started`
  /// event the UI can observe.
  Future<void> startPlaylist(int playlistId);

  /// The live player event stream. Emits an initial `snapshot` event.
  Stream<PlayerEventUpdate> playerEvents();

  /// The long-lived library event stream (manual and automatic rescans).
  Stream<LibraryScanEvent> libraryEvents();

  Stream<AudioEvent> audioEvents();

  /// The system output volume, 0-100.
  Future<int> getVolume();

  /// Sets the system output volume, 0-100. Returns the value the backend
  /// actually applied (it may clamp).
  Future<int> setVolume(int percent);

  /// Triggers a full rescan and streams its progress.
  Stream<LibraryScanEvent> rescan();

  /// Imports one music volume and streams its library changes.
  Stream<LibraryScanEvent> importMusicVolume(String sourcePath);

  /// Lists saved playlists. Entries are always empty on this call - use
  /// [getPlaylist] to load a playlist's entries.
  Future<List<MediaPlaylist>> listPlaylists();

  /// Loads one playlist with its entries resolved against the library cache.
  Future<MediaPlaylist> getPlaylist(int playlistId);

  Future<MediaPlaylist> createPlaylist(String name);

  /// Renames [playlistId]. The reply carries no entries, like
  /// [listPlaylists]. Fails with `alreadyExists` when another playlist has
  /// the name, `invalidInput` for an empty name, `notFound` for an unknown id.
  Future<MediaPlaylist> renamePlaylist({
    required int playlistId,
    required String name,
  });

  /// Deletes [playlistId] with all its entries. The tracks stay in the
  /// library. Fails with `notFound` for an unknown id.
  Future<void> deletePlaylist(int playlistId);

  /// Removes one entry - its [MediaPlaylistEntry.id], not the media id, since
  /// the same track can be in a playlist more than once - and returns the
  /// playlist as it is now, positions closed up.
  Future<MediaPlaylist> removePlaylistEntry(int entryId);

  Future<MediaPlaylistEntry> addPlaylistEntry({
    required int playlistId,
    required int mediaId,
  });

  /// Fetches a track's cover art, or `null` if it has none. Only worth
  /// calling when the track's `hasCoverArt` is `true` - a track search/list
  /// result reports this accurately.
  Future<Uint8List?> getTrackCoverArt(int mediaId);

  /// Fetches a playlist's cover art (borrowed from its first entry with
  /// artwork), or `null` if it has none. Only worth calling when the
  /// playlist's `hasCoverArt` is `true`, which only `getPlaylist` reports
  /// accurately - `listPlaylists` always reports `false`.
  Future<Uint8List?> getPlaylistCoverArt(int playlistId);

  /// Completes once the backend answered a short call, throws otherwise.
  /// Detects a backend that still holds its socket but no longer answers
  /// (#58), which the event streams alone never notice.
  Future<void> checkAlive();

  /// Tears down and rebuilds the underlying transport connection. Used by
  /// the connection-loss reconnect loop; safe to call repeatedly.
  Future<void> reconnect();

  /// Releases the underlying channel. Call once when the media section is
  /// left for good.
  Future<void> dispose();
}
