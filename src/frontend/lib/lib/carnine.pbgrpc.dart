// This is a generated file - do not edit.
//
// Generated from carnine.proto.

// @dart = 3.3

// ignore_for_file: annotate_overrides, camel_case_types, comment_references
// ignore_for_file: constant_identifier_names
// ignore_for_file: curly_braces_in_flow_control_structures
// ignore_for_file: deprecated_member_use_from_same_package, library_prefixes
// ignore_for_file: non_constant_identifier_names, prefer_relative_imports

import 'dart:async' as $async;
import 'dart:core' as $core;

import 'package:grpc/service_api.dart' as $grpc;
import 'package:protobuf/protobuf.dart' as $pb;

import 'carnine.pb.dart' as $0;

export 'carnine.pb.dart';

@$pb.GrpcServiceName('carnine.CarnineService')
class CarnineServiceClient extends $grpc.Client {
  /// The hostname for this service.
  static const $core.String defaultHost = '';

  /// OAuth scopes needed for the client.
  static const $core.List<$core.String> oauthScopes = [
    '',
  ];

  CarnineServiceClient(super.channel, {super.options, super.interceptors});

  $grpc.ResponseFuture<$0.CanDataResponse> getCanData(
    $0.CanDataRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getCanData, request, options: options);
  }

  // method descriptors

  static final _$getCanData =
      $grpc.ClientMethod<$0.CanDataRequest, $0.CanDataResponse>(
          '/carnine.CarnineService/GetCanData',
          ($0.CanDataRequest value) => value.writeToBuffer(),
          $0.CanDataResponse.fromBuffer);
}

@$pb.GrpcServiceName('carnine.CarnineService')
abstract class CarnineServiceBase extends $grpc.Service {
  $core.String get $name => 'carnine.CarnineService';

  CarnineServiceBase() {
    $addMethod($grpc.ServiceMethod<$0.CanDataRequest, $0.CanDataResponse>(
        'GetCanData',
        getCanData_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.CanDataRequest.fromBuffer(value),
        ($0.CanDataResponse value) => value.writeToBuffer()));
  }

  $async.Future<$0.CanDataResponse> getCanData_Pre($grpc.ServiceCall $call,
      $async.Future<$0.CanDataRequest> $request) async {
    return getCanData($call, await $request);
  }

  $async.Future<$0.CanDataResponse> getCanData(
      $grpc.ServiceCall call, $0.CanDataRequest request);
}

@$pb.GrpcServiceName('carnine.MediaService')
class MediaServiceClient extends $grpc.Client {
  /// The hostname for this service.
  static const $core.String defaultHost = '';

  /// OAuth scopes needed for the client.
  static const $core.List<$core.String> oauthScopes = [
    '',
  ];

  MediaServiceClient(super.channel, {super.options, super.interceptors});

  $grpc.ResponseFuture<$0.ServiceVersion> getServiceVersion(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getServiceVersion, request, options: options);
  }

  $grpc.ResponseFuture<$0.CommandResponse> play(
    $0.PlayRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$play, request, options: options);
  }

  $grpc.ResponseFuture<$0.CommandResponse> pause(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$pause, request, options: options);
  }

  $grpc.ResponseFuture<$0.CommandResponse> stop(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$stop, request, options: options);
  }

  $grpc.ResponseFuture<$0.CommandResponse> next(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$next, request, options: options);
  }

  $grpc.ResponseFuture<$0.CommandResponse> previous(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$previous, request, options: options);
  }

  /// Moves the current track by delta_ms, relative to where it is now; the
  /// queue stays. Stops at the start and at a known end; a paused track stays
  /// paused. FAILED_PRECONDITION without a loaded track.
  $grpc.ResponseFuture<$0.CommandResponse> seek(
    $0.SeekRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$seek, request, options: options);
  }

  $grpc.ResponseFuture<$0.CommandResponse> restartCurrentTrack(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$restartCurrentTrack, request, options: options);
  }

  $grpc.ResponseFuture<$0.CommandResponse> playQueueEntry(
    $0.PlayQueueEntryRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$playQueueEntry, request, options: options);
  }

  $grpc.ResponseFuture<$0.CommandResponse> playPlaylist(
    $0.PlayPlaylistRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$playPlaylist, request, options: options);
  }

  $grpc.ResponseFuture<$0.PlayerState> getPlayerState(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getPlayerState, request, options: options);
  }

  $grpc.ResponseFuture<$0.SearchMediaResponse> searchMedia(
    $0.SearchMediaRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$searchMedia, request, options: options);
  }

  $grpc.ResponseStream<$0.LibraryEvent> importMusicVolume(
    $0.ImportMusicVolumeRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createStreamingCall(
        _$importMusicVolume, $async.Stream.fromIterable([request]),
        options: options);
  }

  $grpc.ResponseStream<$0.LibraryEvent> rescanMedia(
    $0.RescanMediaRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createStreamingCall(
        _$rescanMedia, $async.Stream.fromIterable([request]),
        options: options);
  }

  $grpc.ResponseStream<$0.LibraryEvent> streamLibraryEvents(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createStreamingCall(
        _$streamLibraryEvents, $async.Stream.fromIterable([request]),
        options: options);
  }

  $grpc.ResponseFuture<$0.Playlist> createPlaylist(
    $0.CreatePlaylistRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$createPlaylist, request, options: options);
  }

  $grpc.ResponseFuture<$0.ListPlaylistsResponse> listPlaylists(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$listPlaylists, request, options: options);
  }

  $grpc.ResponseFuture<$0.PlaylistEntry> addPlaylistEntry(
    $0.AddPlaylistEntryRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$addPlaylistEntry, request, options: options);
  }

  $grpc.ResponseFuture<$0.Playlist> getPlaylist(
    $0.GetPlaylistRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getPlaylist, request, options: options);
  }

  /// A new name for the playlist, trimmed like CreatePlaylist. INVALID_ARGUMENT
  /// for an empty name, ALREADY_EXISTS when another playlist has it,
  /// NOT_FOUND for an unknown id. Returns the playlist without its entries.
  $grpc.ResponseFuture<$0.Playlist> renamePlaylist(
    $0.RenamePlaylistRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$renamePlaylist, request, options: options);
  }

  /// Deletes the playlist with its entries. If it is the one loaded, the
  /// current track plays on as a loose track. NOT_FOUND for an unknown id.
  $grpc.ResponseFuture<$0.Empty> deletePlaylist(
    $0.DeletePlaylistRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$deletePlaylist, request, options: options);
  }

  /// Takes one entry out of its playlist; the entries after it move up, so
  /// positions stay 0..n-1. If the playlist is loaded, its queue follows; for
  /// the current track the player goes on to the following one, in the same
  /// state (playing or paused), or stops when none follows. Returns the
  /// playlist as it is now. NOT_FOUND for an unknown entry id.
  $grpc.ResponseFuture<$0.Playlist> removePlaylistEntry(
    $0.RemovePlaylistEntryRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$removePlaylistEntry, request, options: options);
  }

  $grpc.ResponseStream<$0.PlayerEvent> streamPlayerEvents(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createStreamingCall(
        _$streamPlayerEvents, $async.Stream.fromIterable([request]),
        options: options);
  }

  $grpc.ResponseFuture<$0.GetCoverArtResponse> getCoverArt(
    $0.GetCoverArtRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getCoverArt, request, options: options);
  }

  $grpc.ResponseFuture<$0.CommandResponse> setRepeatMode(
    $0.SetRepeatModeRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$setRepeatMode, request, options: options);
  }

  $grpc.ResponseFuture<$0.CommandResponse> setShuffleMode(
    $0.SetShuffleModeRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$setShuffleMode, request, options: options);
  }

  // method descriptors

  static final _$getServiceVersion =
      $grpc.ClientMethod<$0.Empty, $0.ServiceVersion>(
          '/carnine.MediaService/GetServiceVersion',
          ($0.Empty value) => value.writeToBuffer(),
          $0.ServiceVersion.fromBuffer);
  static final _$play = $grpc.ClientMethod<$0.PlayRequest, $0.CommandResponse>(
      '/carnine.MediaService/Play',
      ($0.PlayRequest value) => value.writeToBuffer(),
      $0.CommandResponse.fromBuffer);
  static final _$pause = $grpc.ClientMethod<$0.Empty, $0.CommandResponse>(
      '/carnine.MediaService/Pause',
      ($0.Empty value) => value.writeToBuffer(),
      $0.CommandResponse.fromBuffer);
  static final _$stop = $grpc.ClientMethod<$0.Empty, $0.CommandResponse>(
      '/carnine.MediaService/Stop',
      ($0.Empty value) => value.writeToBuffer(),
      $0.CommandResponse.fromBuffer);
  static final _$next = $grpc.ClientMethod<$0.Empty, $0.CommandResponse>(
      '/carnine.MediaService/Next',
      ($0.Empty value) => value.writeToBuffer(),
      $0.CommandResponse.fromBuffer);
  static final _$previous = $grpc.ClientMethod<$0.Empty, $0.CommandResponse>(
      '/carnine.MediaService/Previous',
      ($0.Empty value) => value.writeToBuffer(),
      $0.CommandResponse.fromBuffer);
  static final _$seek = $grpc.ClientMethod<$0.SeekRequest, $0.CommandResponse>(
      '/carnine.MediaService/Seek',
      ($0.SeekRequest value) => value.writeToBuffer(),
      $0.CommandResponse.fromBuffer);
  static final _$restartCurrentTrack =
      $grpc.ClientMethod<$0.Empty, $0.CommandResponse>(
          '/carnine.MediaService/RestartCurrentTrack',
          ($0.Empty value) => value.writeToBuffer(),
          $0.CommandResponse.fromBuffer);
  static final _$playQueueEntry =
      $grpc.ClientMethod<$0.PlayQueueEntryRequest, $0.CommandResponse>(
          '/carnine.MediaService/PlayQueueEntry',
          ($0.PlayQueueEntryRequest value) => value.writeToBuffer(),
          $0.CommandResponse.fromBuffer);
  static final _$playPlaylist =
      $grpc.ClientMethod<$0.PlayPlaylistRequest, $0.CommandResponse>(
          '/carnine.MediaService/PlayPlaylist',
          ($0.PlayPlaylistRequest value) => value.writeToBuffer(),
          $0.CommandResponse.fromBuffer);
  static final _$getPlayerState = $grpc.ClientMethod<$0.Empty, $0.PlayerState>(
      '/carnine.MediaService/GetPlayerState',
      ($0.Empty value) => value.writeToBuffer(),
      $0.PlayerState.fromBuffer);
  static final _$searchMedia =
      $grpc.ClientMethod<$0.SearchMediaRequest, $0.SearchMediaResponse>(
          '/carnine.MediaService/SearchMedia',
          ($0.SearchMediaRequest value) => value.writeToBuffer(),
          $0.SearchMediaResponse.fromBuffer);
  static final _$importMusicVolume =
      $grpc.ClientMethod<$0.ImportMusicVolumeRequest, $0.LibraryEvent>(
          '/carnine.MediaService/ImportMusicVolume',
          ($0.ImportMusicVolumeRequest value) => value.writeToBuffer(),
          $0.LibraryEvent.fromBuffer);
  static final _$rescanMedia =
      $grpc.ClientMethod<$0.RescanMediaRequest, $0.LibraryEvent>(
          '/carnine.MediaService/RescanMedia',
          ($0.RescanMediaRequest value) => value.writeToBuffer(),
          $0.LibraryEvent.fromBuffer);
  static final _$streamLibraryEvents =
      $grpc.ClientMethod<$0.Empty, $0.LibraryEvent>(
          '/carnine.MediaService/StreamLibraryEvents',
          ($0.Empty value) => value.writeToBuffer(),
          $0.LibraryEvent.fromBuffer);
  static final _$createPlaylist =
      $grpc.ClientMethod<$0.CreatePlaylistRequest, $0.Playlist>(
          '/carnine.MediaService/CreatePlaylist',
          ($0.CreatePlaylistRequest value) => value.writeToBuffer(),
          $0.Playlist.fromBuffer);
  static final _$listPlaylists =
      $grpc.ClientMethod<$0.Empty, $0.ListPlaylistsResponse>(
          '/carnine.MediaService/ListPlaylists',
          ($0.Empty value) => value.writeToBuffer(),
          $0.ListPlaylistsResponse.fromBuffer);
  static final _$addPlaylistEntry =
      $grpc.ClientMethod<$0.AddPlaylistEntryRequest, $0.PlaylistEntry>(
          '/carnine.MediaService/AddPlaylistEntry',
          ($0.AddPlaylistEntryRequest value) => value.writeToBuffer(),
          $0.PlaylistEntry.fromBuffer);
  static final _$getPlaylist =
      $grpc.ClientMethod<$0.GetPlaylistRequest, $0.Playlist>(
          '/carnine.MediaService/GetPlaylist',
          ($0.GetPlaylistRequest value) => value.writeToBuffer(),
          $0.Playlist.fromBuffer);
  static final _$renamePlaylist =
      $grpc.ClientMethod<$0.RenamePlaylistRequest, $0.Playlist>(
          '/carnine.MediaService/RenamePlaylist',
          ($0.RenamePlaylistRequest value) => value.writeToBuffer(),
          $0.Playlist.fromBuffer);
  static final _$deletePlaylist =
      $grpc.ClientMethod<$0.DeletePlaylistRequest, $0.Empty>(
          '/carnine.MediaService/DeletePlaylist',
          ($0.DeletePlaylistRequest value) => value.writeToBuffer(),
          $0.Empty.fromBuffer);
  static final _$removePlaylistEntry =
      $grpc.ClientMethod<$0.RemovePlaylistEntryRequest, $0.Playlist>(
          '/carnine.MediaService/RemovePlaylistEntry',
          ($0.RemovePlaylistEntryRequest value) => value.writeToBuffer(),
          $0.Playlist.fromBuffer);
  static final _$streamPlayerEvents =
      $grpc.ClientMethod<$0.Empty, $0.PlayerEvent>(
          '/carnine.MediaService/StreamPlayerEvents',
          ($0.Empty value) => value.writeToBuffer(),
          $0.PlayerEvent.fromBuffer);
  static final _$getCoverArt =
      $grpc.ClientMethod<$0.GetCoverArtRequest, $0.GetCoverArtResponse>(
          '/carnine.MediaService/GetCoverArt',
          ($0.GetCoverArtRequest value) => value.writeToBuffer(),
          $0.GetCoverArtResponse.fromBuffer);
  static final _$setRepeatMode =
      $grpc.ClientMethod<$0.SetRepeatModeRequest, $0.CommandResponse>(
          '/carnine.MediaService/SetRepeatMode',
          ($0.SetRepeatModeRequest value) => value.writeToBuffer(),
          $0.CommandResponse.fromBuffer);
  static final _$setShuffleMode =
      $grpc.ClientMethod<$0.SetShuffleModeRequest, $0.CommandResponse>(
          '/carnine.MediaService/SetShuffleMode',
          ($0.SetShuffleModeRequest value) => value.writeToBuffer(),
          $0.CommandResponse.fromBuffer);
}

@$pb.GrpcServiceName('carnine.MediaService')
abstract class MediaServiceBase extends $grpc.Service {
  $core.String get $name => 'carnine.MediaService';

  MediaServiceBase() {
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.ServiceVersion>(
        'GetServiceVersion',
        getServiceVersion_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.ServiceVersion value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.PlayRequest, $0.CommandResponse>(
        'Play',
        play_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.PlayRequest.fromBuffer(value),
        ($0.CommandResponse value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.CommandResponse>(
        'Pause',
        pause_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.CommandResponse value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.CommandResponse>(
        'Stop',
        stop_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.CommandResponse value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.CommandResponse>(
        'Next',
        next_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.CommandResponse value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.CommandResponse>(
        'Previous',
        previous_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.CommandResponse value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.SeekRequest, $0.CommandResponse>(
        'Seek',
        seek_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.SeekRequest.fromBuffer(value),
        ($0.CommandResponse value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.CommandResponse>(
        'RestartCurrentTrack',
        restartCurrentTrack_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.CommandResponse value) => value.writeToBuffer()));
    $addMethod(
        $grpc.ServiceMethod<$0.PlayQueueEntryRequest, $0.CommandResponse>(
            'PlayQueueEntry',
            playQueueEntry_Pre,
            false,
            false,
            ($core.List<$core.int> value) =>
                $0.PlayQueueEntryRequest.fromBuffer(value),
            ($0.CommandResponse value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.PlayPlaylistRequest, $0.CommandResponse>(
        'PlayPlaylist',
        playPlaylist_Pre,
        false,
        false,
        ($core.List<$core.int> value) =>
            $0.PlayPlaylistRequest.fromBuffer(value),
        ($0.CommandResponse value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.PlayerState>(
        'GetPlayerState',
        getPlayerState_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.PlayerState value) => value.writeToBuffer()));
    $addMethod(
        $grpc.ServiceMethod<$0.SearchMediaRequest, $0.SearchMediaResponse>(
            'SearchMedia',
            searchMedia_Pre,
            false,
            false,
            ($core.List<$core.int> value) =>
                $0.SearchMediaRequest.fromBuffer(value),
            ($0.SearchMediaResponse value) => value.writeToBuffer()));
    $addMethod(
        $grpc.ServiceMethod<$0.ImportMusicVolumeRequest, $0.LibraryEvent>(
            'ImportMusicVolume',
            importMusicVolume_Pre,
            false,
            true,
            ($core.List<$core.int> value) =>
                $0.ImportMusicVolumeRequest.fromBuffer(value),
            ($0.LibraryEvent value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.RescanMediaRequest, $0.LibraryEvent>(
        'RescanMedia',
        rescanMedia_Pre,
        false,
        true,
        ($core.List<$core.int> value) =>
            $0.RescanMediaRequest.fromBuffer(value),
        ($0.LibraryEvent value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.LibraryEvent>(
        'StreamLibraryEvents',
        streamLibraryEvents_Pre,
        false,
        true,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.LibraryEvent value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.CreatePlaylistRequest, $0.Playlist>(
        'CreatePlaylist',
        createPlaylist_Pre,
        false,
        false,
        ($core.List<$core.int> value) =>
            $0.CreatePlaylistRequest.fromBuffer(value),
        ($0.Playlist value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.ListPlaylistsResponse>(
        'ListPlaylists',
        listPlaylists_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.ListPlaylistsResponse value) => value.writeToBuffer()));
    $addMethod(
        $grpc.ServiceMethod<$0.AddPlaylistEntryRequest, $0.PlaylistEntry>(
            'AddPlaylistEntry',
            addPlaylistEntry_Pre,
            false,
            false,
            ($core.List<$core.int> value) =>
                $0.AddPlaylistEntryRequest.fromBuffer(value),
            ($0.PlaylistEntry value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.GetPlaylistRequest, $0.Playlist>(
        'GetPlaylist',
        getPlaylist_Pre,
        false,
        false,
        ($core.List<$core.int> value) =>
            $0.GetPlaylistRequest.fromBuffer(value),
        ($0.Playlist value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.RenamePlaylistRequest, $0.Playlist>(
        'RenamePlaylist',
        renamePlaylist_Pre,
        false,
        false,
        ($core.List<$core.int> value) =>
            $0.RenamePlaylistRequest.fromBuffer(value),
        ($0.Playlist value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.DeletePlaylistRequest, $0.Empty>(
        'DeletePlaylist',
        deletePlaylist_Pre,
        false,
        false,
        ($core.List<$core.int> value) =>
            $0.DeletePlaylistRequest.fromBuffer(value),
        ($0.Empty value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.RemovePlaylistEntryRequest, $0.Playlist>(
        'RemovePlaylistEntry',
        removePlaylistEntry_Pre,
        false,
        false,
        ($core.List<$core.int> value) =>
            $0.RemovePlaylistEntryRequest.fromBuffer(value),
        ($0.Playlist value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.PlayerEvent>(
        'StreamPlayerEvents',
        streamPlayerEvents_Pre,
        false,
        true,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.PlayerEvent value) => value.writeToBuffer()));
    $addMethod(
        $grpc.ServiceMethod<$0.GetCoverArtRequest, $0.GetCoverArtResponse>(
            'GetCoverArt',
            getCoverArt_Pre,
            false,
            false,
            ($core.List<$core.int> value) =>
                $0.GetCoverArtRequest.fromBuffer(value),
            ($0.GetCoverArtResponse value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.SetRepeatModeRequest, $0.CommandResponse>(
        'SetRepeatMode',
        setRepeatMode_Pre,
        false,
        false,
        ($core.List<$core.int> value) =>
            $0.SetRepeatModeRequest.fromBuffer(value),
        ($0.CommandResponse value) => value.writeToBuffer()));
    $addMethod(
        $grpc.ServiceMethod<$0.SetShuffleModeRequest, $0.CommandResponse>(
            'SetShuffleMode',
            setShuffleMode_Pre,
            false,
            false,
            ($core.List<$core.int> value) =>
                $0.SetShuffleModeRequest.fromBuffer(value),
            ($0.CommandResponse value) => value.writeToBuffer()));
  }

  $async.Future<$0.ServiceVersion> getServiceVersion_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return getServiceVersion($call, await $request);
  }

  $async.Future<$0.ServiceVersion> getServiceVersion(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.CommandResponse> play_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.PlayRequest> $request) async {
    return play($call, await $request);
  }

  $async.Future<$0.CommandResponse> play(
      $grpc.ServiceCall call, $0.PlayRequest request);

  $async.Future<$0.CommandResponse> pause_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return pause($call, await $request);
  }

  $async.Future<$0.CommandResponse> pause(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.CommandResponse> stop_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return stop($call, await $request);
  }

  $async.Future<$0.CommandResponse> stop(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.CommandResponse> next_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return next($call, await $request);
  }

  $async.Future<$0.CommandResponse> next(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.CommandResponse> previous_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return previous($call, await $request);
  }

  $async.Future<$0.CommandResponse> previous(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.CommandResponse> seek_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.SeekRequest> $request) async {
    return seek($call, await $request);
  }

  $async.Future<$0.CommandResponse> seek(
      $grpc.ServiceCall call, $0.SeekRequest request);

  $async.Future<$0.CommandResponse> restartCurrentTrack_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return restartCurrentTrack($call, await $request);
  }

  $async.Future<$0.CommandResponse> restartCurrentTrack(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.CommandResponse> playQueueEntry_Pre($grpc.ServiceCall $call,
      $async.Future<$0.PlayQueueEntryRequest> $request) async {
    return playQueueEntry($call, await $request);
  }

  $async.Future<$0.CommandResponse> playQueueEntry(
      $grpc.ServiceCall call, $0.PlayQueueEntryRequest request);

  $async.Future<$0.CommandResponse> playPlaylist_Pre($grpc.ServiceCall $call,
      $async.Future<$0.PlayPlaylistRequest> $request) async {
    return playPlaylist($call, await $request);
  }

  $async.Future<$0.CommandResponse> playPlaylist(
      $grpc.ServiceCall call, $0.PlayPlaylistRequest request);

  $async.Future<$0.PlayerState> getPlayerState_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return getPlayerState($call, await $request);
  }

  $async.Future<$0.PlayerState> getPlayerState(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.SearchMediaResponse> searchMedia_Pre($grpc.ServiceCall $call,
      $async.Future<$0.SearchMediaRequest> $request) async {
    return searchMedia($call, await $request);
  }

  $async.Future<$0.SearchMediaResponse> searchMedia(
      $grpc.ServiceCall call, $0.SearchMediaRequest request);

  $async.Stream<$0.LibraryEvent> importMusicVolume_Pre($grpc.ServiceCall $call,
      $async.Future<$0.ImportMusicVolumeRequest> $request) async* {
    yield* importMusicVolume($call, await $request);
  }

  $async.Stream<$0.LibraryEvent> importMusicVolume(
      $grpc.ServiceCall call, $0.ImportMusicVolumeRequest request);

  $async.Stream<$0.LibraryEvent> rescanMedia_Pre($grpc.ServiceCall $call,
      $async.Future<$0.RescanMediaRequest> $request) async* {
    yield* rescanMedia($call, await $request);
  }

  $async.Stream<$0.LibraryEvent> rescanMedia(
      $grpc.ServiceCall call, $0.RescanMediaRequest request);

  $async.Stream<$0.LibraryEvent> streamLibraryEvents_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async* {
    yield* streamLibraryEvents($call, await $request);
  }

  $async.Stream<$0.LibraryEvent> streamLibraryEvents(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.Playlist> createPlaylist_Pre($grpc.ServiceCall $call,
      $async.Future<$0.CreatePlaylistRequest> $request) async {
    return createPlaylist($call, await $request);
  }

  $async.Future<$0.Playlist> createPlaylist(
      $grpc.ServiceCall call, $0.CreatePlaylistRequest request);

  $async.Future<$0.ListPlaylistsResponse> listPlaylists_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return listPlaylists($call, await $request);
  }

  $async.Future<$0.ListPlaylistsResponse> listPlaylists(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.PlaylistEntry> addPlaylistEntry_Pre($grpc.ServiceCall $call,
      $async.Future<$0.AddPlaylistEntryRequest> $request) async {
    return addPlaylistEntry($call, await $request);
  }

  $async.Future<$0.PlaylistEntry> addPlaylistEntry(
      $grpc.ServiceCall call, $0.AddPlaylistEntryRequest request);

  $async.Future<$0.Playlist> getPlaylist_Pre($grpc.ServiceCall $call,
      $async.Future<$0.GetPlaylistRequest> $request) async {
    return getPlaylist($call, await $request);
  }

  $async.Future<$0.Playlist> getPlaylist(
      $grpc.ServiceCall call, $0.GetPlaylistRequest request);

  $async.Future<$0.Playlist> renamePlaylist_Pre($grpc.ServiceCall $call,
      $async.Future<$0.RenamePlaylistRequest> $request) async {
    return renamePlaylist($call, await $request);
  }

  $async.Future<$0.Playlist> renamePlaylist(
      $grpc.ServiceCall call, $0.RenamePlaylistRequest request);

  $async.Future<$0.Empty> deletePlaylist_Pre($grpc.ServiceCall $call,
      $async.Future<$0.DeletePlaylistRequest> $request) async {
    return deletePlaylist($call, await $request);
  }

  $async.Future<$0.Empty> deletePlaylist(
      $grpc.ServiceCall call, $0.DeletePlaylistRequest request);

  $async.Future<$0.Playlist> removePlaylistEntry_Pre($grpc.ServiceCall $call,
      $async.Future<$0.RemovePlaylistEntryRequest> $request) async {
    return removePlaylistEntry($call, await $request);
  }

  $async.Future<$0.Playlist> removePlaylistEntry(
      $grpc.ServiceCall call, $0.RemovePlaylistEntryRequest request);

  $async.Stream<$0.PlayerEvent> streamPlayerEvents_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async* {
    yield* streamPlayerEvents($call, await $request);
  }

  $async.Stream<$0.PlayerEvent> streamPlayerEvents(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.GetCoverArtResponse> getCoverArt_Pre($grpc.ServiceCall $call,
      $async.Future<$0.GetCoverArtRequest> $request) async {
    return getCoverArt($call, await $request);
  }

  $async.Future<$0.GetCoverArtResponse> getCoverArt(
      $grpc.ServiceCall call, $0.GetCoverArtRequest request);

  $async.Future<$0.CommandResponse> setRepeatMode_Pre($grpc.ServiceCall $call,
      $async.Future<$0.SetRepeatModeRequest> $request) async {
    return setRepeatMode($call, await $request);
  }

  $async.Future<$0.CommandResponse> setRepeatMode(
      $grpc.ServiceCall call, $0.SetRepeatModeRequest request);

  $async.Future<$0.CommandResponse> setShuffleMode_Pre($grpc.ServiceCall $call,
      $async.Future<$0.SetShuffleModeRequest> $request) async {
    return setShuffleMode($call, await $request);
  }

  $async.Future<$0.CommandResponse> setShuffleMode(
      $grpc.ServiceCall call, $0.SetShuffleModeRequest request);
}

@$pb.GrpcServiceName('carnine.AudioService')
class AudioServiceClient extends $grpc.Client {
  /// The hostname for this service.
  static const $core.String defaultHost = '';

  /// OAuth scopes needed for the client.
  static const $core.List<$core.String> oauthScopes = [
    '',
  ];

  AudioServiceClient(super.channel, {super.options, super.interceptors});

  $grpc.ResponseFuture<$0.ServiceVersion> getServiceVersion(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getServiceVersion, request, options: options);
  }

  $grpc.ResponseFuture<$0.VolumeResponse> getVolume(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getVolume, request, options: options);
  }

  $grpc.ResponseFuture<$0.VolumeResponse> setVolume(
    $0.SetVolumeRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$setVolume, request, options: options);
  }

  $grpc.ResponseStream<$0.AudioEvent> streamAudioEvents(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createStreamingCall(
        _$streamAudioEvents, $async.Stream.fromIterable([request]),
        options: options);
  }

  /// The device's sound cards and which one the backend plays on (#48). The
  /// output is set in the configuration (`[audio] output_card`, an ALSA card
  /// id) and takes effect when the backend starts; without it the backend
  /// plays on the system default (on the Pi the card 0 the image chose).
  $grpc.ResponseFuture<$0.AudioOutputs> listAudioOutputs(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$listAudioOutputs, request, options: options);
  }

  // method descriptors

  static final _$getServiceVersion =
      $grpc.ClientMethod<$0.Empty, $0.ServiceVersion>(
          '/carnine.AudioService/GetServiceVersion',
          ($0.Empty value) => value.writeToBuffer(),
          $0.ServiceVersion.fromBuffer);
  static final _$getVolume = $grpc.ClientMethod<$0.Empty, $0.VolumeResponse>(
      '/carnine.AudioService/GetVolume',
      ($0.Empty value) => value.writeToBuffer(),
      $0.VolumeResponse.fromBuffer);
  static final _$setVolume =
      $grpc.ClientMethod<$0.SetVolumeRequest, $0.VolumeResponse>(
          '/carnine.AudioService/SetVolume',
          ($0.SetVolumeRequest value) => value.writeToBuffer(),
          $0.VolumeResponse.fromBuffer);
  static final _$streamAudioEvents =
      $grpc.ClientMethod<$0.Empty, $0.AudioEvent>(
          '/carnine.AudioService/StreamAudioEvents',
          ($0.Empty value) => value.writeToBuffer(),
          $0.AudioEvent.fromBuffer);
  static final _$listAudioOutputs =
      $grpc.ClientMethod<$0.Empty, $0.AudioOutputs>(
          '/carnine.AudioService/ListAudioOutputs',
          ($0.Empty value) => value.writeToBuffer(),
          $0.AudioOutputs.fromBuffer);
}

@$pb.GrpcServiceName('carnine.AudioService')
abstract class AudioServiceBase extends $grpc.Service {
  $core.String get $name => 'carnine.AudioService';

  AudioServiceBase() {
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.ServiceVersion>(
        'GetServiceVersion',
        getServiceVersion_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.ServiceVersion value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.VolumeResponse>(
        'GetVolume',
        getVolume_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.VolumeResponse value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.SetVolumeRequest, $0.VolumeResponse>(
        'SetVolume',
        setVolume_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.SetVolumeRequest.fromBuffer(value),
        ($0.VolumeResponse value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.AudioEvent>(
        'StreamAudioEvents',
        streamAudioEvents_Pre,
        false,
        true,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.AudioEvent value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.AudioOutputs>(
        'ListAudioOutputs',
        listAudioOutputs_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.AudioOutputs value) => value.writeToBuffer()));
  }

  $async.Future<$0.ServiceVersion> getServiceVersion_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return getServiceVersion($call, await $request);
  }

  $async.Future<$0.ServiceVersion> getServiceVersion(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.VolumeResponse> getVolume_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return getVolume($call, await $request);
  }

  $async.Future<$0.VolumeResponse> getVolume(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.VolumeResponse> setVolume_Pre($grpc.ServiceCall $call,
      $async.Future<$0.SetVolumeRequest> $request) async {
    return setVolume($call, await $request);
  }

  $async.Future<$0.VolumeResponse> setVolume(
      $grpc.ServiceCall call, $0.SetVolumeRequest request);

  $async.Stream<$0.AudioEvent> streamAudioEvents_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async* {
    yield* streamAudioEvents($call, await $request);
  }

  $async.Stream<$0.AudioEvent> streamAudioEvents(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.AudioOutputs> listAudioOutputs_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return listAudioOutputs($call, await $request);
  }

  $async.Future<$0.AudioOutputs> listAudioOutputs(
      $grpc.ServiceCall call, $0.Empty request);
}

@$pb.GrpcServiceName('carnine.ConfigService')
class ConfigServiceClient extends $grpc.Client {
  /// The hostname for this service.
  static const $core.String defaultHost = '';

  /// OAuth scopes needed for the client.
  static const $core.List<$core.String> oauthScopes = [
    '',
  ];

  ConfigServiceClient(super.channel, {super.options, super.interceptors});

  $grpc.ResponseFuture<$0.Configuration> getConfiguration(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getConfiguration, request, options: options);
  }

  /// Installation values of the expert page (#138): the schema the page
  /// builds its fields from, with each value, where it comes from and
  /// whether it waits for a restart. Secrets are never part of it. Texts
  /// (group, label, help, choice labels) in the requested language (#217).
  $grpc.ResponseFuture<$0.InstallSettings> getInstallSettings(
    $0.GetInstallSettingsRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getInstallSettings, request, options: options);
  }

  /// Writes the changes to config.d/99-ui.toml after checking the whole
  /// configuration with them; the previous file is kept as 99-ui.toml.bak.
  /// Values take effect when the backend starts again. Needs the exit
  /// password: PERMISSION_DENIED when it is wrong, INVALID_ARGUMENT for an
  /// unknown key, a value of the wrong type or a configuration that would not
  /// start (nothing is written then), INTERNAL when the file cannot be written.
  $grpc.ResponseFuture<$0.InstallSettings> saveInstallSettings(
    $0.SaveInstallSettingsRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$saveInstallSettings, request, options: options);
  }

  // method descriptors

  static final _$getConfiguration =
      $grpc.ClientMethod<$0.Empty, $0.Configuration>(
          '/carnine.ConfigService/GetConfiguration',
          ($0.Empty value) => value.writeToBuffer(),
          $0.Configuration.fromBuffer);
  static final _$getInstallSettings =
      $grpc.ClientMethod<$0.GetInstallSettingsRequest, $0.InstallSettings>(
          '/carnine.ConfigService/GetInstallSettings',
          ($0.GetInstallSettingsRequest value) => value.writeToBuffer(),
          $0.InstallSettings.fromBuffer);
  static final _$saveInstallSettings =
      $grpc.ClientMethod<$0.SaveInstallSettingsRequest, $0.InstallSettings>(
          '/carnine.ConfigService/SaveInstallSettings',
          ($0.SaveInstallSettingsRequest value) => value.writeToBuffer(),
          $0.InstallSettings.fromBuffer);
}

@$pb.GrpcServiceName('carnine.ConfigService')
abstract class ConfigServiceBase extends $grpc.Service {
  $core.String get $name => 'carnine.ConfigService';

  ConfigServiceBase() {
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.Configuration>(
        'GetConfiguration',
        getConfiguration_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.Configuration value) => value.writeToBuffer()));
    $addMethod(
        $grpc.ServiceMethod<$0.GetInstallSettingsRequest, $0.InstallSettings>(
            'GetInstallSettings',
            getInstallSettings_Pre,
            false,
            false,
            ($core.List<$core.int> value) =>
                $0.GetInstallSettingsRequest.fromBuffer(value),
            ($0.InstallSettings value) => value.writeToBuffer()));
    $addMethod(
        $grpc.ServiceMethod<$0.SaveInstallSettingsRequest, $0.InstallSettings>(
            'SaveInstallSettings',
            saveInstallSettings_Pre,
            false,
            false,
            ($core.List<$core.int> value) =>
                $0.SaveInstallSettingsRequest.fromBuffer(value),
            ($0.InstallSettings value) => value.writeToBuffer()));
  }

  $async.Future<$0.Configuration> getConfiguration_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return getConfiguration($call, await $request);
  }

  $async.Future<$0.Configuration> getConfiguration(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.InstallSettings> getInstallSettings_Pre(
      $grpc.ServiceCall $call,
      $async.Future<$0.GetInstallSettingsRequest> $request) async {
    return getInstallSettings($call, await $request);
  }

  $async.Future<$0.InstallSettings> getInstallSettings(
      $grpc.ServiceCall call, $0.GetInstallSettingsRequest request);

  $async.Future<$0.InstallSettings> saveInstallSettings_Pre(
      $grpc.ServiceCall $call,
      $async.Future<$0.SaveInstallSettingsRequest> $request) async {
    return saveInstallSettings($call, await $request);
  }

  $async.Future<$0.InstallSettings> saveInstallSettings(
      $grpc.ServiceCall call, $0.SaveInstallSettingsRequest request);
}

@$pb.GrpcServiceName('carnine.SystemService')
class SystemServiceClient extends $grpc.Client {
  /// The hostname for this service.
  static const $core.String defaultHost = '';

  /// OAuth scopes needed for the client.
  static const $core.List<$core.String> oauthScopes = [
    '',
  ];

  SystemServiceClient(super.channel, {super.options, super.interceptors});

  $grpc.ResponseFuture<$0.CommandResponse> reportUiReady(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$reportUiReady, request, options: options);
  }

  /// Latest sampled health snapshot. Answered from the sampler's cache, so
  /// calling this never triggers a read of /proc or /sys.
  $grpc.ResponseFuture<$0.SystemMetrics> getSystemMetrics(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getSystemMetrics, request, options: options);
  }

  /// Pushes a snapshot on every CPU sample (system.metrics_interval_seconds),
  /// starting with the current one.
  $grpc.ResponseStream<$0.SystemMetrics> streamSystemMetrics(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createStreamingCall(
        _$streamSystemMetrics, $async.Stream.fromIterable([request]),
        options: options);
  }

  /// Whether the CPU is too hot (#70). The backend decides, with hysteresis
  /// (system.cpu_temperature_warn_celsius / _clear_celsius), so every UI
  /// agrees. Absent a thermal zone (e.g. WSL) it never reports overheated.
  $grpc.ResponseFuture<$0.ThermalStatus> getThermalStatus(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getThermalStatus, request, options: options);
  }

  /// Starts with the current status, then pushes one on every change.
  $grpc.ResponseStream<$0.ThermalStatus> streamThermalStatus(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createStreamingCall(
        _$streamThermalStatus, $async.Stream.fromIterable([request]),
        options: options);
  }

  /// What the car power supply (AuPrV1_1, docs/23-power-supply.md) last
  /// reported. Answers with configured = false on a device without one.
  $grpc.ResponseFuture<$0.PowerSupplyStatus> getPowerSupplyStatus(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getPowerSupplyStatus, request, options: options);
  }

  /// Starts with the current status, then pushes one on every change of
  /// connection, ignition, state or input voltage.
  $grpc.ResponseStream<$0.PowerSupplyStatus> streamPowerSupplyStatus(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createStreamingCall(
        _$streamPowerSupplyStatus, $async.Stream.fromIterable([request]),
        options: options);
  }

  /// The licence texts of what the image ships (#123): source offer, the
  /// CarNine packages' copyright files and the lists of the libraries in
  /// them, read from /usr/share/doc. Missing ones are left out, so on a
  /// development machine the list may be empty. The UI's own Dart and engine
  /// licences are not in it (NOTICES.Z).
  $grpc.ResponseFuture<$0.LicenseList> getLicenses(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getLicenses, request, options: options);
  }

  /// Holds the power supply in its service mode (watchdog off) or ends it
  /// (#36). The UI turns it on before "Beenden" leaves for the maintenance
  /// mode and off on its next start. The backend keeps it and sends it again
  /// after every reconnect of the supply. Succeeds without a supply too.
  $grpc.ResponseFuture<$0.PowerSupplyStatus> setPowerSupplyServiceMode(
    $0.PowerSupplyServiceModeRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$setPowerSupplyServiceMode, request,
        options: options);
  }

  /// What the UI keeps across restarts, stored in the media database next to
  /// the resume state. Unknown values are the UI's to ignore.
  $grpc.ResponseFuture<$0.UiState> getUiState(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getUiState, request, options: options);
  }

  $grpc.ResponseFuture<$0.CommandResponse> saveUiState(
    $0.UiState request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$saveUiState, request, options: options);
  }

  /// The password "Beenden" in the options asks for (#51). The backend keeps
  /// only an Argon2id hash: the factory default from the configuration, a
  /// changed one in /etc/carnine/config.d/30-exit-password.toml. Verify
  /// answers valid = false for a wrong password; it is not an error.
  $grpc.ResponseFuture<$0.ExitPasswordCheck> verifyExitPassword(
    $0.ExitPasswordRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$verifyExitPassword, request, options: options);
  }

  /// Needs the current password. PERMISSION_DENIED when it is wrong,
  /// INVALID_ARGUMENT when the new one breaks the rules (4 to 64 characters,
  /// no control characters), INTERNAL when it cannot be stored. The new
  /// password counts at once and survives restarts and deployments.
  $grpc.ResponseFuture<$0.CommandResponse> setExitPassword(
    $0.SetExitPasswordRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$setExitPassword, request, options: options);
  }

  /// Display backlight over a PWM channel (`[display.backlight]`, a display
  /// modified for it). Answers with configured = false without one. The
  /// level survives restarts; percent 0 is the dimmest the configuration
  /// allows (min_percent), never dark.
  $grpc.ResponseFuture<$0.DisplayBrightness> getDisplayBrightness(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getDisplayBrightness, request, options: options);
  }

  /// INVALID_ARGUMENT above 100, FAILED_PRECONDITION without a backlight,
  /// UNAVAILABLE when the PWM channel cannot be driven.
  $grpc.ResponseFuture<$0.DisplayBrightness> setDisplayBrightness(
    $0.SetDisplayBrightnessRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$setDisplayBrightness, request, options: options);
  }

  /// Reverse gear (#137), from the source `[reverse_gear]` names: a GPIO
  /// input, the demo source, or none (configured = false). The camera page
  /// comes up on GEAR_IN. UNKNOWN is never "out": the line cannot be read,
  /// or the demo source has not been set yet.
  $grpc.ResponseFuture<$0.ReverseGearStatus> getReverseGear(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getReverseGear, request, options: options);
  }

  /// Starts with the current status, then pushes one on every change.
  $grpc.ResponseStream<$0.ReverseGearStatus> streamReverseGear(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createStreamingCall(
        _$streamReverseGear, $async.Stream.fromIterable([request]),
        options: options);
  }

  /// Only with source = "demo" (WSL, trade fair); FAILED_PRECONDITION for
  /// every other source, so a client cannot overrule the car.
  /// INVALID_ARGUMENT for REVERSE_GEAR_UNSPECIFIED.
  $grpc.ResponseFuture<$0.ReverseGearStatus> setReverseGear(
    $0.SetReverseGearRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$setReverseGear, request, options: options);
  }

  /// Updates from GitHub releases on demand (#148, docs/07). Never automatic:
  /// the backend checks once after start and on CheckForUpdate, downloads
  /// only on DownloadUpdate and installs only on InstallUpdate. Off
  /// ([update] enabled = false) every call answers UPDATE_STATE_DISABLED.
  $grpc.ResponseFuture<$0.UpdateStatus> getUpdateStatus(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getUpdateStatus, request, options: options);
  }

  /// Starts with the current status, then pushes one on every change,
  /// download progress included (about every 256 KiB).
  $grpc.ResponseStream<$0.UpdateStatus> streamUpdateStatus(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createStreamingCall(
        _$streamUpdateStatus, $async.Stream.fromIterable([request]),
        options: options);
  }

  /// Asks the source for the newest release; answers when the check is done.
  /// Without a network the state is UNAVAILABLE with UPDATE_PROBLEM_NO_NETWORK,
  /// not an error.
  $grpc.ResponseFuture<$0.UpdateStatus> checkForUpdate(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$checkForUpdate, request, options: options);
  }

  /// Starts downloading the release the last check found (state AVAILABLE)
  /// and returns at once; the state goes DOWNLOADING, then READY or FAILED.
  /// FAILED_PRECONDITION without a newer release or while one is running.
  $grpc.ResponseFuture<$0.UpdateStatus> downloadUpdate(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$downloadUpdate, request, options: options);
  }

  /// Installs a release from the cache through the root helper: the
  /// downloaded newer one, or an older one from cached_versions to go back.
  /// Signature and checksums are checked again. FAILED_PRECONDITION while the
  /// car moves (UPDATE_PROBLEM_NOT_NOW) or when the version is not cached.
  /// The state goes INSTALLING; the backend and the UI restart with the new
  /// packages, so a client reconnects and reads INSTALLED or FAILED.
  $grpc.ResponseFuture<$0.UpdateStatus> installUpdate(
    $0.InstallUpdateRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$installUpdate, request, options: options);
  }

  // method descriptors

  static final _$reportUiReady =
      $grpc.ClientMethod<$0.Empty, $0.CommandResponse>(
          '/carnine.SystemService/ReportUiReady',
          ($0.Empty value) => value.writeToBuffer(),
          $0.CommandResponse.fromBuffer);
  static final _$getSystemMetrics =
      $grpc.ClientMethod<$0.Empty, $0.SystemMetrics>(
          '/carnine.SystemService/GetSystemMetrics',
          ($0.Empty value) => value.writeToBuffer(),
          $0.SystemMetrics.fromBuffer);
  static final _$streamSystemMetrics =
      $grpc.ClientMethod<$0.Empty, $0.SystemMetrics>(
          '/carnine.SystemService/StreamSystemMetrics',
          ($0.Empty value) => value.writeToBuffer(),
          $0.SystemMetrics.fromBuffer);
  static final _$getThermalStatus =
      $grpc.ClientMethod<$0.Empty, $0.ThermalStatus>(
          '/carnine.SystemService/GetThermalStatus',
          ($0.Empty value) => value.writeToBuffer(),
          $0.ThermalStatus.fromBuffer);
  static final _$streamThermalStatus =
      $grpc.ClientMethod<$0.Empty, $0.ThermalStatus>(
          '/carnine.SystemService/StreamThermalStatus',
          ($0.Empty value) => value.writeToBuffer(),
          $0.ThermalStatus.fromBuffer);
  static final _$getPowerSupplyStatus =
      $grpc.ClientMethod<$0.Empty, $0.PowerSupplyStatus>(
          '/carnine.SystemService/GetPowerSupplyStatus',
          ($0.Empty value) => value.writeToBuffer(),
          $0.PowerSupplyStatus.fromBuffer);
  static final _$streamPowerSupplyStatus =
      $grpc.ClientMethod<$0.Empty, $0.PowerSupplyStatus>(
          '/carnine.SystemService/StreamPowerSupplyStatus',
          ($0.Empty value) => value.writeToBuffer(),
          $0.PowerSupplyStatus.fromBuffer);
  static final _$getLicenses = $grpc.ClientMethod<$0.Empty, $0.LicenseList>(
      '/carnine.SystemService/GetLicenses',
      ($0.Empty value) => value.writeToBuffer(),
      $0.LicenseList.fromBuffer);
  static final _$setPowerSupplyServiceMode = $grpc.ClientMethod<
          $0.PowerSupplyServiceModeRequest, $0.PowerSupplyStatus>(
      '/carnine.SystemService/SetPowerSupplyServiceMode',
      ($0.PowerSupplyServiceModeRequest value) => value.writeToBuffer(),
      $0.PowerSupplyStatus.fromBuffer);
  static final _$getUiState = $grpc.ClientMethod<$0.Empty, $0.UiState>(
      '/carnine.SystemService/GetUiState',
      ($0.Empty value) => value.writeToBuffer(),
      $0.UiState.fromBuffer);
  static final _$saveUiState =
      $grpc.ClientMethod<$0.UiState, $0.CommandResponse>(
          '/carnine.SystemService/SaveUiState',
          ($0.UiState value) => value.writeToBuffer(),
          $0.CommandResponse.fromBuffer);
  static final _$verifyExitPassword =
      $grpc.ClientMethod<$0.ExitPasswordRequest, $0.ExitPasswordCheck>(
          '/carnine.SystemService/VerifyExitPassword',
          ($0.ExitPasswordRequest value) => value.writeToBuffer(),
          $0.ExitPasswordCheck.fromBuffer);
  static final _$setExitPassword =
      $grpc.ClientMethod<$0.SetExitPasswordRequest, $0.CommandResponse>(
          '/carnine.SystemService/SetExitPassword',
          ($0.SetExitPasswordRequest value) => value.writeToBuffer(),
          $0.CommandResponse.fromBuffer);
  static final _$getDisplayBrightness =
      $grpc.ClientMethod<$0.Empty, $0.DisplayBrightness>(
          '/carnine.SystemService/GetDisplayBrightness',
          ($0.Empty value) => value.writeToBuffer(),
          $0.DisplayBrightness.fromBuffer);
  static final _$setDisplayBrightness =
      $grpc.ClientMethod<$0.SetDisplayBrightnessRequest, $0.DisplayBrightness>(
          '/carnine.SystemService/SetDisplayBrightness',
          ($0.SetDisplayBrightnessRequest value) => value.writeToBuffer(),
          $0.DisplayBrightness.fromBuffer);
  static final _$getReverseGear =
      $grpc.ClientMethod<$0.Empty, $0.ReverseGearStatus>(
          '/carnine.SystemService/GetReverseGear',
          ($0.Empty value) => value.writeToBuffer(),
          $0.ReverseGearStatus.fromBuffer);
  static final _$streamReverseGear =
      $grpc.ClientMethod<$0.Empty, $0.ReverseGearStatus>(
          '/carnine.SystemService/StreamReverseGear',
          ($0.Empty value) => value.writeToBuffer(),
          $0.ReverseGearStatus.fromBuffer);
  static final _$setReverseGear =
      $grpc.ClientMethod<$0.SetReverseGearRequest, $0.ReverseGearStatus>(
          '/carnine.SystemService/SetReverseGear',
          ($0.SetReverseGearRequest value) => value.writeToBuffer(),
          $0.ReverseGearStatus.fromBuffer);
  static final _$getUpdateStatus =
      $grpc.ClientMethod<$0.Empty, $0.UpdateStatus>(
          '/carnine.SystemService/GetUpdateStatus',
          ($0.Empty value) => value.writeToBuffer(),
          $0.UpdateStatus.fromBuffer);
  static final _$streamUpdateStatus =
      $grpc.ClientMethod<$0.Empty, $0.UpdateStatus>(
          '/carnine.SystemService/StreamUpdateStatus',
          ($0.Empty value) => value.writeToBuffer(),
          $0.UpdateStatus.fromBuffer);
  static final _$checkForUpdate = $grpc.ClientMethod<$0.Empty, $0.UpdateStatus>(
      '/carnine.SystemService/CheckForUpdate',
      ($0.Empty value) => value.writeToBuffer(),
      $0.UpdateStatus.fromBuffer);
  static final _$downloadUpdate = $grpc.ClientMethod<$0.Empty, $0.UpdateStatus>(
      '/carnine.SystemService/DownloadUpdate',
      ($0.Empty value) => value.writeToBuffer(),
      $0.UpdateStatus.fromBuffer);
  static final _$installUpdate =
      $grpc.ClientMethod<$0.InstallUpdateRequest, $0.UpdateStatus>(
          '/carnine.SystemService/InstallUpdate',
          ($0.InstallUpdateRequest value) => value.writeToBuffer(),
          $0.UpdateStatus.fromBuffer);
}

@$pb.GrpcServiceName('carnine.SystemService')
abstract class SystemServiceBase extends $grpc.Service {
  $core.String get $name => 'carnine.SystemService';

  SystemServiceBase() {
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.CommandResponse>(
        'ReportUiReady',
        reportUiReady_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.CommandResponse value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.SystemMetrics>(
        'GetSystemMetrics',
        getSystemMetrics_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.SystemMetrics value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.SystemMetrics>(
        'StreamSystemMetrics',
        streamSystemMetrics_Pre,
        false,
        true,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.SystemMetrics value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.ThermalStatus>(
        'GetThermalStatus',
        getThermalStatus_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.ThermalStatus value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.ThermalStatus>(
        'StreamThermalStatus',
        streamThermalStatus_Pre,
        false,
        true,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.ThermalStatus value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.PowerSupplyStatus>(
        'GetPowerSupplyStatus',
        getPowerSupplyStatus_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.PowerSupplyStatus value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.PowerSupplyStatus>(
        'StreamPowerSupplyStatus',
        streamPowerSupplyStatus_Pre,
        false,
        true,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.PowerSupplyStatus value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.LicenseList>(
        'GetLicenses',
        getLicenses_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.LicenseList value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.PowerSupplyServiceModeRequest,
            $0.PowerSupplyStatus>(
        'SetPowerSupplyServiceMode',
        setPowerSupplyServiceMode_Pre,
        false,
        false,
        ($core.List<$core.int> value) =>
            $0.PowerSupplyServiceModeRequest.fromBuffer(value),
        ($0.PowerSupplyStatus value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.UiState>(
        'GetUiState',
        getUiState_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.UiState value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.UiState, $0.CommandResponse>(
        'SaveUiState',
        saveUiState_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.UiState.fromBuffer(value),
        ($0.CommandResponse value) => value.writeToBuffer()));
    $addMethod(
        $grpc.ServiceMethod<$0.ExitPasswordRequest, $0.ExitPasswordCheck>(
            'VerifyExitPassword',
            verifyExitPassword_Pre,
            false,
            false,
            ($core.List<$core.int> value) =>
                $0.ExitPasswordRequest.fromBuffer(value),
            ($0.ExitPasswordCheck value) => value.writeToBuffer()));
    $addMethod(
        $grpc.ServiceMethod<$0.SetExitPasswordRequest, $0.CommandResponse>(
            'SetExitPassword',
            setExitPassword_Pre,
            false,
            false,
            ($core.List<$core.int> value) =>
                $0.SetExitPasswordRequest.fromBuffer(value),
            ($0.CommandResponse value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.DisplayBrightness>(
        'GetDisplayBrightness',
        getDisplayBrightness_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.DisplayBrightness value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.SetDisplayBrightnessRequest,
            $0.DisplayBrightness>(
        'SetDisplayBrightness',
        setDisplayBrightness_Pre,
        false,
        false,
        ($core.List<$core.int> value) =>
            $0.SetDisplayBrightnessRequest.fromBuffer(value),
        ($0.DisplayBrightness value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.ReverseGearStatus>(
        'GetReverseGear',
        getReverseGear_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.ReverseGearStatus value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.ReverseGearStatus>(
        'StreamReverseGear',
        streamReverseGear_Pre,
        false,
        true,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.ReverseGearStatus value) => value.writeToBuffer()));
    $addMethod(
        $grpc.ServiceMethod<$0.SetReverseGearRequest, $0.ReverseGearStatus>(
            'SetReverseGear',
            setReverseGear_Pre,
            false,
            false,
            ($core.List<$core.int> value) =>
                $0.SetReverseGearRequest.fromBuffer(value),
            ($0.ReverseGearStatus value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.UpdateStatus>(
        'GetUpdateStatus',
        getUpdateStatus_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.UpdateStatus value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.UpdateStatus>(
        'StreamUpdateStatus',
        streamUpdateStatus_Pre,
        false,
        true,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.UpdateStatus value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.UpdateStatus>(
        'CheckForUpdate',
        checkForUpdate_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.UpdateStatus value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.UpdateStatus>(
        'DownloadUpdate',
        downloadUpdate_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.UpdateStatus value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.InstallUpdateRequest, $0.UpdateStatus>(
        'InstallUpdate',
        installUpdate_Pre,
        false,
        false,
        ($core.List<$core.int> value) =>
            $0.InstallUpdateRequest.fromBuffer(value),
        ($0.UpdateStatus value) => value.writeToBuffer()));
  }

  $async.Future<$0.CommandResponse> reportUiReady_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return reportUiReady($call, await $request);
  }

  $async.Future<$0.CommandResponse> reportUiReady(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.SystemMetrics> getSystemMetrics_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return getSystemMetrics($call, await $request);
  }

  $async.Future<$0.SystemMetrics> getSystemMetrics(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Stream<$0.SystemMetrics> streamSystemMetrics_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async* {
    yield* streamSystemMetrics($call, await $request);
  }

  $async.Stream<$0.SystemMetrics> streamSystemMetrics(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.ThermalStatus> getThermalStatus_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return getThermalStatus($call, await $request);
  }

  $async.Future<$0.ThermalStatus> getThermalStatus(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Stream<$0.ThermalStatus> streamThermalStatus_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async* {
    yield* streamThermalStatus($call, await $request);
  }

  $async.Stream<$0.ThermalStatus> streamThermalStatus(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.PowerSupplyStatus> getPowerSupplyStatus_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return getPowerSupplyStatus($call, await $request);
  }

  $async.Future<$0.PowerSupplyStatus> getPowerSupplyStatus(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Stream<$0.PowerSupplyStatus> streamPowerSupplyStatus_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async* {
    yield* streamPowerSupplyStatus($call, await $request);
  }

  $async.Stream<$0.PowerSupplyStatus> streamPowerSupplyStatus(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.LicenseList> getLicenses_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return getLicenses($call, await $request);
  }

  $async.Future<$0.LicenseList> getLicenses(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.PowerSupplyStatus> setPowerSupplyServiceMode_Pre(
      $grpc.ServiceCall $call,
      $async.Future<$0.PowerSupplyServiceModeRequest> $request) async {
    return setPowerSupplyServiceMode($call, await $request);
  }

  $async.Future<$0.PowerSupplyStatus> setPowerSupplyServiceMode(
      $grpc.ServiceCall call, $0.PowerSupplyServiceModeRequest request);

  $async.Future<$0.UiState> getUiState_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return getUiState($call, await $request);
  }

  $async.Future<$0.UiState> getUiState(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.CommandResponse> saveUiState_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.UiState> $request) async {
    return saveUiState($call, await $request);
  }

  $async.Future<$0.CommandResponse> saveUiState(
      $grpc.ServiceCall call, $0.UiState request);

  $async.Future<$0.ExitPasswordCheck> verifyExitPassword_Pre(
      $grpc.ServiceCall $call,
      $async.Future<$0.ExitPasswordRequest> $request) async {
    return verifyExitPassword($call, await $request);
  }

  $async.Future<$0.ExitPasswordCheck> verifyExitPassword(
      $grpc.ServiceCall call, $0.ExitPasswordRequest request);

  $async.Future<$0.CommandResponse> setExitPassword_Pre($grpc.ServiceCall $call,
      $async.Future<$0.SetExitPasswordRequest> $request) async {
    return setExitPassword($call, await $request);
  }

  $async.Future<$0.CommandResponse> setExitPassword(
      $grpc.ServiceCall call, $0.SetExitPasswordRequest request);

  $async.Future<$0.DisplayBrightness> getDisplayBrightness_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return getDisplayBrightness($call, await $request);
  }

  $async.Future<$0.DisplayBrightness> getDisplayBrightness(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.DisplayBrightness> setDisplayBrightness_Pre(
      $grpc.ServiceCall $call,
      $async.Future<$0.SetDisplayBrightnessRequest> $request) async {
    return setDisplayBrightness($call, await $request);
  }

  $async.Future<$0.DisplayBrightness> setDisplayBrightness(
      $grpc.ServiceCall call, $0.SetDisplayBrightnessRequest request);

  $async.Future<$0.ReverseGearStatus> getReverseGear_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return getReverseGear($call, await $request);
  }

  $async.Future<$0.ReverseGearStatus> getReverseGear(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Stream<$0.ReverseGearStatus> streamReverseGear_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async* {
    yield* streamReverseGear($call, await $request);
  }

  $async.Stream<$0.ReverseGearStatus> streamReverseGear(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.ReverseGearStatus> setReverseGear_Pre(
      $grpc.ServiceCall $call,
      $async.Future<$0.SetReverseGearRequest> $request) async {
    return setReverseGear($call, await $request);
  }

  $async.Future<$0.ReverseGearStatus> setReverseGear(
      $grpc.ServiceCall call, $0.SetReverseGearRequest request);

  $async.Future<$0.UpdateStatus> getUpdateStatus_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return getUpdateStatus($call, await $request);
  }

  $async.Future<$0.UpdateStatus> getUpdateStatus(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Stream<$0.UpdateStatus> streamUpdateStatus_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async* {
    yield* streamUpdateStatus($call, await $request);
  }

  $async.Stream<$0.UpdateStatus> streamUpdateStatus(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.UpdateStatus> checkForUpdate_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return checkForUpdate($call, await $request);
  }

  $async.Future<$0.UpdateStatus> checkForUpdate(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.UpdateStatus> downloadUpdate_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return downloadUpdate($call, await $request);
  }

  $async.Future<$0.UpdateStatus> downloadUpdate(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.UpdateStatus> installUpdate_Pre($grpc.ServiceCall $call,
      $async.Future<$0.InstallUpdateRequest> $request) async {
    return installUpdate($call, await $request);
  }

  $async.Future<$0.UpdateStatus> installUpdate(
      $grpc.ServiceCall call, $0.InstallUpdateRequest request);
}

/// Routing, own position and place search for the navigation page (ADR-021).
/// Units are SI; failures are gRPC status codes: UNAVAILABLE (router down),
/// NOT_FOUND (no route, or no replay running), FAILED_PRECONDITION (no origin
/// given and no fix), INVALID_ARGUMENT (bad coordinates).
@$pb.GrpcServiceName('carnine.NavigationService')
class NavigationServiceClient extends $grpc.Client {
  /// The hostname for this service.
  static const $core.String defaultHost = '';

  /// OAuth scopes needed for the client.
  static const $core.List<$core.String> oauthScopes = [
    '',
  ];

  NavigationServiceClient(super.channel, {super.options, super.interceptors});

  $grpc.ResponseFuture<$0.ServiceVersion> getServiceVersion(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getServiceVersion, request, options: options);
  }

  $grpc.ResponseFuture<$0.NavigationStatus> getNavigationStatus(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getNavigationStatus, request, options: options);
  }

  $grpc.ResponseFuture<$0.SearchPlacesResponse> searchPlaces(
    $0.SearchPlacesRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$searchPlaces, request, options: options);
  }

  /// Street, locality and district at a position, for "where am I" without a
  /// route. Empty fields when nothing is known there or the names database
  /// predates September 2026; UNAVAILABLE without a names database.
  $grpc.ResponseFuture<$0.LocationName> getLocationName(
    $0.GetLocationNameRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getLocationName, request, options: options);
  }

  /// PERMISSION_DENIED in trade fair mode ([navigation] demo_mode with the
  /// replay as position source): the tour follows its own route, so a route
  /// to another destination would be left at once and computed again and
  /// again (#174). The tour's route comes from GetReplayRoute. Other replays
  /// route anywhere.
  $grpc.ResponseFuture<$0.Route> computeRoute(
    $0.ComputeRouteRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$computeRoute, request, options: options);
  }

  /// The route of the running NMEA replay, map-matched against the recorded
  /// fixes, so position and route come from the same recording.
  $grpc.ResponseFuture<$0.Route> getReplayRoute(
    $0.GetReplayRouteRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getReplayRoute, request, options: options);
  }

  /// Fixes at the source's rate (1 Hz for NMEA), heading unsmoothed.
  $grpc.ResponseStream<$0.PositionFix> streamPositions(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createStreamingCall(
        _$streamPositions, $async.Stream.fromIterable([request]),
        options: options);
  }

  /// Switches writing the GPS receiver's raw NMEA to a file in
  /// navigation.track_directory, live and kept across restarts. Such a file
  /// works as a replay_file. FAILED_PRECONDITION without a track directory.
  /// Answers with the status after the change.
  $grpc.ResponseFuture<$0.NavigationStatus> setTrackRecording(
    $0.SetTrackRecordingRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$setTrackRecording, request, options: options);
  }

  /// Spoken turn announcements. The map library sends the texts it may speak
  /// for the next maneuver ahead, so the backend synthesizes them in the
  /// background; Announce then speaks one, over the music. Both answer OK and
  /// do nothing while speech is off or no voice is installed.
  $grpc.ResponseFuture<$0.Empty> prepareAnnouncements(
    $0.PrepareAnnouncementsRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$prepareAnnouncements, request, options: options);
  }

  $grpc.ResponseFuture<$0.Empty> announce(
    $0.AnnounceRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$announce, request, options: options);
  }

  $grpc.ResponseFuture<$0.VoiceSettings> getVoiceSettings(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getVoiceSettings, request, options: options);
  }

  /// Saved, so it survives a restart. Answers with the settings after the change.
  $grpc.ResponseFuture<$0.VoiceSettings> setVoiceSettings(
    $0.SetVoiceSettingsRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$setVoiceSettings, request, options: options);
  }

  // method descriptors

  static final _$getServiceVersion =
      $grpc.ClientMethod<$0.Empty, $0.ServiceVersion>(
          '/carnine.NavigationService/GetServiceVersion',
          ($0.Empty value) => value.writeToBuffer(),
          $0.ServiceVersion.fromBuffer);
  static final _$getNavigationStatus =
      $grpc.ClientMethod<$0.Empty, $0.NavigationStatus>(
          '/carnine.NavigationService/GetNavigationStatus',
          ($0.Empty value) => value.writeToBuffer(),
          $0.NavigationStatus.fromBuffer);
  static final _$searchPlaces =
      $grpc.ClientMethod<$0.SearchPlacesRequest, $0.SearchPlacesResponse>(
          '/carnine.NavigationService/SearchPlaces',
          ($0.SearchPlacesRequest value) => value.writeToBuffer(),
          $0.SearchPlacesResponse.fromBuffer);
  static final _$getLocationName =
      $grpc.ClientMethod<$0.GetLocationNameRequest, $0.LocationName>(
          '/carnine.NavigationService/GetLocationName',
          ($0.GetLocationNameRequest value) => value.writeToBuffer(),
          $0.LocationName.fromBuffer);
  static final _$computeRoute =
      $grpc.ClientMethod<$0.ComputeRouteRequest, $0.Route>(
          '/carnine.NavigationService/ComputeRoute',
          ($0.ComputeRouteRequest value) => value.writeToBuffer(),
          $0.Route.fromBuffer);
  static final _$getReplayRoute =
      $grpc.ClientMethod<$0.GetReplayRouteRequest, $0.Route>(
          '/carnine.NavigationService/GetReplayRoute',
          ($0.GetReplayRouteRequest value) => value.writeToBuffer(),
          $0.Route.fromBuffer);
  static final _$streamPositions = $grpc.ClientMethod<$0.Empty, $0.PositionFix>(
      '/carnine.NavigationService/StreamPositions',
      ($0.Empty value) => value.writeToBuffer(),
      $0.PositionFix.fromBuffer);
  static final _$setTrackRecording =
      $grpc.ClientMethod<$0.SetTrackRecordingRequest, $0.NavigationStatus>(
          '/carnine.NavigationService/SetTrackRecording',
          ($0.SetTrackRecordingRequest value) => value.writeToBuffer(),
          $0.NavigationStatus.fromBuffer);
  static final _$prepareAnnouncements =
      $grpc.ClientMethod<$0.PrepareAnnouncementsRequest, $0.Empty>(
          '/carnine.NavigationService/PrepareAnnouncements',
          ($0.PrepareAnnouncementsRequest value) => value.writeToBuffer(),
          $0.Empty.fromBuffer);
  static final _$announce = $grpc.ClientMethod<$0.AnnounceRequest, $0.Empty>(
      '/carnine.NavigationService/Announce',
      ($0.AnnounceRequest value) => value.writeToBuffer(),
      $0.Empty.fromBuffer);
  static final _$getVoiceSettings =
      $grpc.ClientMethod<$0.Empty, $0.VoiceSettings>(
          '/carnine.NavigationService/GetVoiceSettings',
          ($0.Empty value) => value.writeToBuffer(),
          $0.VoiceSettings.fromBuffer);
  static final _$setVoiceSettings =
      $grpc.ClientMethod<$0.SetVoiceSettingsRequest, $0.VoiceSettings>(
          '/carnine.NavigationService/SetVoiceSettings',
          ($0.SetVoiceSettingsRequest value) => value.writeToBuffer(),
          $0.VoiceSettings.fromBuffer);
}

@$pb.GrpcServiceName('carnine.NavigationService')
abstract class NavigationServiceBase extends $grpc.Service {
  $core.String get $name => 'carnine.NavigationService';

  NavigationServiceBase() {
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.ServiceVersion>(
        'GetServiceVersion',
        getServiceVersion_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.ServiceVersion value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.NavigationStatus>(
        'GetNavigationStatus',
        getNavigationStatus_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.NavigationStatus value) => value.writeToBuffer()));
    $addMethod(
        $grpc.ServiceMethod<$0.SearchPlacesRequest, $0.SearchPlacesResponse>(
            'SearchPlaces',
            searchPlaces_Pre,
            false,
            false,
            ($core.List<$core.int> value) =>
                $0.SearchPlacesRequest.fromBuffer(value),
            ($0.SearchPlacesResponse value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.GetLocationNameRequest, $0.LocationName>(
        'GetLocationName',
        getLocationName_Pre,
        false,
        false,
        ($core.List<$core.int> value) =>
            $0.GetLocationNameRequest.fromBuffer(value),
        ($0.LocationName value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.ComputeRouteRequest, $0.Route>(
        'ComputeRoute',
        computeRoute_Pre,
        false,
        false,
        ($core.List<$core.int> value) =>
            $0.ComputeRouteRequest.fromBuffer(value),
        ($0.Route value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.GetReplayRouteRequest, $0.Route>(
        'GetReplayRoute',
        getReplayRoute_Pre,
        false,
        false,
        ($core.List<$core.int> value) =>
            $0.GetReplayRouteRequest.fromBuffer(value),
        ($0.Route value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.PositionFix>(
        'StreamPositions',
        streamPositions_Pre,
        false,
        true,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.PositionFix value) => value.writeToBuffer()));
    $addMethod(
        $grpc.ServiceMethod<$0.SetTrackRecordingRequest, $0.NavigationStatus>(
            'SetTrackRecording',
            setTrackRecording_Pre,
            false,
            false,
            ($core.List<$core.int> value) =>
                $0.SetTrackRecordingRequest.fromBuffer(value),
            ($0.NavigationStatus value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.PrepareAnnouncementsRequest, $0.Empty>(
        'PrepareAnnouncements',
        prepareAnnouncements_Pre,
        false,
        false,
        ($core.List<$core.int> value) =>
            $0.PrepareAnnouncementsRequest.fromBuffer(value),
        ($0.Empty value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.AnnounceRequest, $0.Empty>(
        'Announce',
        announce_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.AnnounceRequest.fromBuffer(value),
        ($0.Empty value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.VoiceSettings>(
        'GetVoiceSettings',
        getVoiceSettings_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.VoiceSettings value) => value.writeToBuffer()));
    $addMethod(
        $grpc.ServiceMethod<$0.SetVoiceSettingsRequest, $0.VoiceSettings>(
            'SetVoiceSettings',
            setVoiceSettings_Pre,
            false,
            false,
            ($core.List<$core.int> value) =>
                $0.SetVoiceSettingsRequest.fromBuffer(value),
            ($0.VoiceSettings value) => value.writeToBuffer()));
  }

  $async.Future<$0.ServiceVersion> getServiceVersion_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return getServiceVersion($call, await $request);
  }

  $async.Future<$0.ServiceVersion> getServiceVersion(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.NavigationStatus> getNavigationStatus_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return getNavigationStatus($call, await $request);
  }

  $async.Future<$0.NavigationStatus> getNavigationStatus(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.SearchPlacesResponse> searchPlaces_Pre(
      $grpc.ServiceCall $call,
      $async.Future<$0.SearchPlacesRequest> $request) async {
    return searchPlaces($call, await $request);
  }

  $async.Future<$0.SearchPlacesResponse> searchPlaces(
      $grpc.ServiceCall call, $0.SearchPlacesRequest request);

  $async.Future<$0.LocationName> getLocationName_Pre($grpc.ServiceCall $call,
      $async.Future<$0.GetLocationNameRequest> $request) async {
    return getLocationName($call, await $request);
  }

  $async.Future<$0.LocationName> getLocationName(
      $grpc.ServiceCall call, $0.GetLocationNameRequest request);

  $async.Future<$0.Route> computeRoute_Pre($grpc.ServiceCall $call,
      $async.Future<$0.ComputeRouteRequest> $request) async {
    return computeRoute($call, await $request);
  }

  $async.Future<$0.Route> computeRoute(
      $grpc.ServiceCall call, $0.ComputeRouteRequest request);

  $async.Future<$0.Route> getReplayRoute_Pre($grpc.ServiceCall $call,
      $async.Future<$0.GetReplayRouteRequest> $request) async {
    return getReplayRoute($call, await $request);
  }

  $async.Future<$0.Route> getReplayRoute(
      $grpc.ServiceCall call, $0.GetReplayRouteRequest request);

  $async.Stream<$0.PositionFix> streamPositions_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async* {
    yield* streamPositions($call, await $request);
  }

  $async.Stream<$0.PositionFix> streamPositions(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.NavigationStatus> setTrackRecording_Pre(
      $grpc.ServiceCall $call,
      $async.Future<$0.SetTrackRecordingRequest> $request) async {
    return setTrackRecording($call, await $request);
  }

  $async.Future<$0.NavigationStatus> setTrackRecording(
      $grpc.ServiceCall call, $0.SetTrackRecordingRequest request);

  $async.Future<$0.Empty> prepareAnnouncements_Pre($grpc.ServiceCall $call,
      $async.Future<$0.PrepareAnnouncementsRequest> $request) async {
    return prepareAnnouncements($call, await $request);
  }

  $async.Future<$0.Empty> prepareAnnouncements(
      $grpc.ServiceCall call, $0.PrepareAnnouncementsRequest request);

  $async.Future<$0.Empty> announce_Pre($grpc.ServiceCall $call,
      $async.Future<$0.AnnounceRequest> $request) async {
    return announce($call, await $request);
  }

  $async.Future<$0.Empty> announce(
      $grpc.ServiceCall call, $0.AnnounceRequest request);

  $async.Future<$0.VoiceSettings> getVoiceSettings_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return getVoiceSettings($call, await $request);
  }

  $async.Future<$0.VoiceSettings> getVoiceSettings(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.VoiceSettings> setVoiceSettings_Pre($grpc.ServiceCall $call,
      $async.Future<$0.SetVoiceSettingsRequest> $request) async {
    return setVoiceSettings($call, await $request);
  }

  $async.Future<$0.VoiceSettings> setVoiceSettings(
      $grpc.ServiceCall call, $0.SetVoiceSettingsRequest request);
}

/// Settings of the reversing camera (video grabber on the camera page). The
/// backend keeps them; the frontend reads them when it opens the camera and
/// hands them to the grabber. Defaults come from [camera] in the
/// configuration; what SaveCameraSettings stores overrides them.
@$pb.GrpcServiceName('carnine.CameraService')
class CameraServiceClient extends $grpc.Client {
  /// The hostname for this service.
  static const $core.String defaultHost = '';

  /// OAuth scopes needed for the client.
  static const $core.List<$core.String> oauthScopes = [
    '',
  ];

  CameraServiceClient(super.channel, {super.options, super.interceptors});

  /// The settings in effect: every field is set.
  $grpc.ResponseFuture<$0.CameraSettings> getCameraSettings(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getCameraSettings, request, options: options);
  }

  /// Stores only the fields that are set and returns the settings in effect.
  /// INVALID_ARGUMENT, and nothing stored, for a device outside /dev/video*
  /// and /dev/v4l/, an unspecified norm, an input above 15 or a width other
  /// than 360 or 720.
  $grpc.ResponseFuture<$0.CameraSettings> saveCameraSettings(
    $0.CameraSettings request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$saveCameraSettings, request, options: options);
  }

  /// Video devices a camera can be on, for a choice in the settings: the
  /// first node of each device, without the SoC's own codec, ISP and decoder
  /// nodes (bcm2835-*, rpi-*).
  $grpc.ResponseFuture<$0.ListCameraDevicesResponse> listCameraDevices(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$listCameraDevices, request, options: options);
  }

  // method descriptors

  static final _$getCameraSettings =
      $grpc.ClientMethod<$0.Empty, $0.CameraSettings>(
          '/carnine.CameraService/GetCameraSettings',
          ($0.Empty value) => value.writeToBuffer(),
          $0.CameraSettings.fromBuffer);
  static final _$saveCameraSettings =
      $grpc.ClientMethod<$0.CameraSettings, $0.CameraSettings>(
          '/carnine.CameraService/SaveCameraSettings',
          ($0.CameraSettings value) => value.writeToBuffer(),
          $0.CameraSettings.fromBuffer);
  static final _$listCameraDevices =
      $grpc.ClientMethod<$0.Empty, $0.ListCameraDevicesResponse>(
          '/carnine.CameraService/ListCameraDevices',
          ($0.Empty value) => value.writeToBuffer(),
          $0.ListCameraDevicesResponse.fromBuffer);
}

@$pb.GrpcServiceName('carnine.CameraService')
abstract class CameraServiceBase extends $grpc.Service {
  $core.String get $name => 'carnine.CameraService';

  CameraServiceBase() {
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.CameraSettings>(
        'GetCameraSettings',
        getCameraSettings_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.CameraSettings value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.CameraSettings, $0.CameraSettings>(
        'SaveCameraSettings',
        saveCameraSettings_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.CameraSettings.fromBuffer(value),
        ($0.CameraSettings value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.ListCameraDevicesResponse>(
        'ListCameraDevices',
        listCameraDevices_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.ListCameraDevicesResponse value) => value.writeToBuffer()));
  }

  $async.Future<$0.CameraSettings> getCameraSettings_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return getCameraSettings($call, await $request);
  }

  $async.Future<$0.CameraSettings> getCameraSettings(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.CameraSettings> saveCameraSettings_Pre(
      $grpc.ServiceCall $call,
      $async.Future<$0.CameraSettings> $request) async {
    return saveCameraSettings($call, await $request);
  }

  $async.Future<$0.CameraSettings> saveCameraSettings(
      $grpc.ServiceCall call, $0.CameraSettings request);

  $async.Future<$0.ListCameraDevicesResponse> listCameraDevices_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return listCameraDevices($call, await $request);
  }

  $async.Future<$0.ListCameraDevicesResponse> listCameraDevices(
      $grpc.ServiceCall call, $0.Empty request);
}

/// Switches and sliders on the "Technik" page, driven over I2C. What an id
/// means in hardware (chip, address, pin) lives only in the backend
/// configuration ([[controls]]); the UI only knows what this service tells
/// it. Without hardware (WSL) the "demo" chip stands in and simply keeps
/// what is set.
@$pb.GrpcServiceName('carnine.ControlService')
class ControlServiceClient extends $grpc.Client {
  /// The hostname for this service.
  static const $core.String defaultHost = '';

  /// OAuth scopes needed for the client.
  static const $core.List<$core.String> oauthScopes = [
    '',
  ];

  ControlServiceClient(super.channel, {super.options, super.interceptors});

  /// Every configured control, in the order the configuration lists them.
  /// Empty when none is configured: the page then has nothing to operate.
  $grpc.ResponseFuture<$0.ControlList> getControls(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getControls, request, options: options);
  }

  /// Starts with the state of every control, then pushes one ControlState
  /// per change - also one made by another client or by the backend itself
  /// (the chip went missing or came back).
  $grpc.ResponseStream<$0.ControlState> streamControlStates(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createStreamingCall(
        _$streamControlStates, $async.Stream.fromIterable([request]),
        options: options);
  }

  /// Sets one control and answers with the state that now applies.
  /// NOT_FOUND for an unknown id, INVALID_ARGUMENT for a value that does not
  /// fit the type (a level for a switch, a level outside min..max),
  /// UNAVAILABLE when the chip does not answer.
  $grpc.ResponseFuture<$0.ControlState> setControlState(
    $0.SetControlStateRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$setControlState, request, options: options);
  }

  // method descriptors

  static final _$getControls = $grpc.ClientMethod<$0.Empty, $0.ControlList>(
      '/carnine.ControlService/GetControls',
      ($0.Empty value) => value.writeToBuffer(),
      $0.ControlList.fromBuffer);
  static final _$streamControlStates =
      $grpc.ClientMethod<$0.Empty, $0.ControlState>(
          '/carnine.ControlService/StreamControlStates',
          ($0.Empty value) => value.writeToBuffer(),
          $0.ControlState.fromBuffer);
  static final _$setControlState =
      $grpc.ClientMethod<$0.SetControlStateRequest, $0.ControlState>(
          '/carnine.ControlService/SetControlState',
          ($0.SetControlStateRequest value) => value.writeToBuffer(),
          $0.ControlState.fromBuffer);
}

@$pb.GrpcServiceName('carnine.ControlService')
abstract class ControlServiceBase extends $grpc.Service {
  $core.String get $name => 'carnine.ControlService';

  ControlServiceBase() {
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.ControlList>(
        'GetControls',
        getControls_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.ControlList value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.ControlState>(
        'StreamControlStates',
        streamControlStates_Pre,
        false,
        true,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.ControlState value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.SetControlStateRequest, $0.ControlState>(
        'SetControlState',
        setControlState_Pre,
        false,
        false,
        ($core.List<$core.int> value) =>
            $0.SetControlStateRequest.fromBuffer(value),
        ($0.ControlState value) => value.writeToBuffer()));
  }

  $async.Future<$0.ControlList> getControls_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return getControls($call, await $request);
  }

  $async.Future<$0.ControlList> getControls(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Stream<$0.ControlState> streamControlStates_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async* {
    yield* streamControlStates($call, await $request);
  }

  $async.Stream<$0.ControlState> streamControlStates(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.ControlState> setControlState_Pre($grpc.ServiceCall $call,
      $async.Future<$0.SetControlStateRequest> $request) async {
    return setControlState($call, await $request);
  }

  $async.Future<$0.ControlState> setControlState(
      $grpc.ServiceCall call, $0.SetControlStateRequest request);
}

/// Bluetooth (#225): the radio, pairing by comparing a six-digit code, and
/// the paired phones. Off until the driver switches it on. Without an
/// adapter or bluetoothd every call answers with available = false or
/// FAILED_PRECONDITION.
@$pb.GrpcServiceName('carnine.BluetoothService')
class BluetoothServiceClient extends $grpc.Client {
  /// The hostname for this service.
  static const $core.String defaultHost = '';

  /// OAuth scopes needed for the client.
  static const $core.List<$core.String> oauthScopes = [
    '',
  ];

  BluetoothServiceClient(super.channel, {super.options, super.interceptors});

  $grpc.ResponseFuture<$0.BluetoothStatus> getBluetoothStatus(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getBluetoothStatus, request, options: options);
  }

  /// Switches Bluetooth on or off; the switch is saved.
  $grpc.ResponseFuture<$0.BluetoothStatus> setBluetoothEnabled(
    $0.SetBluetoothEnabledRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$setBluetoothEnabled, request, options: options);
  }

  /// BLUETOOTH_STATUS_SNAPSHOT first, then every event as it happens.
  $grpc.ResponseStream<$0.BluetoothEvent> streamBluetoothEvents(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createStreamingCall(
        _$streamBluetoothEvents, $async.Stream.fromIterable([request]),
        options: options);
  }

  /// Opens the pairing window (pairing_window_seconds): the car is visible
  /// and pairable until a phone paired, the window ran out or it was
  /// cancelled. Fails with RESOURCE_EXHAUSTED at max_paired_devices.
  $grpc.ResponseFuture<$0.CommandResponse> startPairing(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$startPairing, request, options: options);
  }

  $grpc.ResponseFuture<$0.CommandResponse> cancelPairing(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$cancelPairing, request, options: options);
  }

  /// The driver's answer to BLUETOOTH_CONFIRM_PASSKEY: the phone shows the
  /// same code (true) or not (false).
  $grpc.ResponseFuture<$0.CommandResponse> confirmPairing(
    $0.ConfirmPairingRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$confirmPairing, request, options: options);
  }

  $grpc.ResponseFuture<$0.PairedDevices> listPairedDevices(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$listPairedDevices, request, options: options);
  }

  $grpc.ResponseFuture<$0.CommandResponse> removePairedDevice(
    $0.RemovePairedDeviceRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$removePairedDevice, request, options: options);
  }

  /// The phone's own play, pause, next and previous (AVRCP), for the media
  /// page while PlayerState.source is PLAYBACK_SOURCE_PHONE. Play makes the
  /// phone the source again (the own music pauses). Answers before the
  /// phone does; FAILED_PRECONDITION without Bluetooth.
  $grpc.ResponseFuture<$0.CommandResponse> controlPhone(
    $0.ControlPhoneRequest request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$controlPhone, request, options: options);
  }

  /// What the phone plays, as far as it tells; empty address without a
  /// phone that has a player.
  $grpc.ResponseFuture<$0.PhoneTrack> getPhoneTrack(
    $0.Empty request, {
    $grpc.CallOptions? options,
  }) {
    return $createUnaryCall(_$getPhoneTrack, request, options: options);
  }

  // method descriptors

  static final _$getBluetoothStatus =
      $grpc.ClientMethod<$0.Empty, $0.BluetoothStatus>(
          '/carnine.BluetoothService/GetBluetoothStatus',
          ($0.Empty value) => value.writeToBuffer(),
          $0.BluetoothStatus.fromBuffer);
  static final _$setBluetoothEnabled =
      $grpc.ClientMethod<$0.SetBluetoothEnabledRequest, $0.BluetoothStatus>(
          '/carnine.BluetoothService/SetBluetoothEnabled',
          ($0.SetBluetoothEnabledRequest value) => value.writeToBuffer(),
          $0.BluetoothStatus.fromBuffer);
  static final _$streamBluetoothEvents =
      $grpc.ClientMethod<$0.Empty, $0.BluetoothEvent>(
          '/carnine.BluetoothService/StreamBluetoothEvents',
          ($0.Empty value) => value.writeToBuffer(),
          $0.BluetoothEvent.fromBuffer);
  static final _$startPairing =
      $grpc.ClientMethod<$0.Empty, $0.CommandResponse>(
          '/carnine.BluetoothService/StartPairing',
          ($0.Empty value) => value.writeToBuffer(),
          $0.CommandResponse.fromBuffer);
  static final _$cancelPairing =
      $grpc.ClientMethod<$0.Empty, $0.CommandResponse>(
          '/carnine.BluetoothService/CancelPairing',
          ($0.Empty value) => value.writeToBuffer(),
          $0.CommandResponse.fromBuffer);
  static final _$confirmPairing =
      $grpc.ClientMethod<$0.ConfirmPairingRequest, $0.CommandResponse>(
          '/carnine.BluetoothService/ConfirmPairing',
          ($0.ConfirmPairingRequest value) => value.writeToBuffer(),
          $0.CommandResponse.fromBuffer);
  static final _$listPairedDevices =
      $grpc.ClientMethod<$0.Empty, $0.PairedDevices>(
          '/carnine.BluetoothService/ListPairedDevices',
          ($0.Empty value) => value.writeToBuffer(),
          $0.PairedDevices.fromBuffer);
  static final _$removePairedDevice =
      $grpc.ClientMethod<$0.RemovePairedDeviceRequest, $0.CommandResponse>(
          '/carnine.BluetoothService/RemovePairedDevice',
          ($0.RemovePairedDeviceRequest value) => value.writeToBuffer(),
          $0.CommandResponse.fromBuffer);
  static final _$controlPhone =
      $grpc.ClientMethod<$0.ControlPhoneRequest, $0.CommandResponse>(
          '/carnine.BluetoothService/ControlPhone',
          ($0.ControlPhoneRequest value) => value.writeToBuffer(),
          $0.CommandResponse.fromBuffer);
  static final _$getPhoneTrack = $grpc.ClientMethod<$0.Empty, $0.PhoneTrack>(
      '/carnine.BluetoothService/GetPhoneTrack',
      ($0.Empty value) => value.writeToBuffer(),
      $0.PhoneTrack.fromBuffer);
}

@$pb.GrpcServiceName('carnine.BluetoothService')
abstract class BluetoothServiceBase extends $grpc.Service {
  $core.String get $name => 'carnine.BluetoothService';

  BluetoothServiceBase() {
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.BluetoothStatus>(
        'GetBluetoothStatus',
        getBluetoothStatus_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.BluetoothStatus value) => value.writeToBuffer()));
    $addMethod(
        $grpc.ServiceMethod<$0.SetBluetoothEnabledRequest, $0.BluetoothStatus>(
            'SetBluetoothEnabled',
            setBluetoothEnabled_Pre,
            false,
            false,
            ($core.List<$core.int> value) =>
                $0.SetBluetoothEnabledRequest.fromBuffer(value),
            ($0.BluetoothStatus value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.BluetoothEvent>(
        'StreamBluetoothEvents',
        streamBluetoothEvents_Pre,
        false,
        true,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.BluetoothEvent value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.CommandResponse>(
        'StartPairing',
        startPairing_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.CommandResponse value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.CommandResponse>(
        'CancelPairing',
        cancelPairing_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.CommandResponse value) => value.writeToBuffer()));
    $addMethod(
        $grpc.ServiceMethod<$0.ConfirmPairingRequest, $0.CommandResponse>(
            'ConfirmPairing',
            confirmPairing_Pre,
            false,
            false,
            ($core.List<$core.int> value) =>
                $0.ConfirmPairingRequest.fromBuffer(value),
            ($0.CommandResponse value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.PairedDevices>(
        'ListPairedDevices',
        listPairedDevices_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.PairedDevices value) => value.writeToBuffer()));
    $addMethod(
        $grpc.ServiceMethod<$0.RemovePairedDeviceRequest, $0.CommandResponse>(
            'RemovePairedDevice',
            removePairedDevice_Pre,
            false,
            false,
            ($core.List<$core.int> value) =>
                $0.RemovePairedDeviceRequest.fromBuffer(value),
            ($0.CommandResponse value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.ControlPhoneRequest, $0.CommandResponse>(
        'ControlPhone',
        controlPhone_Pre,
        false,
        false,
        ($core.List<$core.int> value) =>
            $0.ControlPhoneRequest.fromBuffer(value),
        ($0.CommandResponse value) => value.writeToBuffer()));
    $addMethod($grpc.ServiceMethod<$0.Empty, $0.PhoneTrack>(
        'GetPhoneTrack',
        getPhoneTrack_Pre,
        false,
        false,
        ($core.List<$core.int> value) => $0.Empty.fromBuffer(value),
        ($0.PhoneTrack value) => value.writeToBuffer()));
  }

  $async.Future<$0.BluetoothStatus> getBluetoothStatus_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return getBluetoothStatus($call, await $request);
  }

  $async.Future<$0.BluetoothStatus> getBluetoothStatus(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.BluetoothStatus> setBluetoothEnabled_Pre(
      $grpc.ServiceCall $call,
      $async.Future<$0.SetBluetoothEnabledRequest> $request) async {
    return setBluetoothEnabled($call, await $request);
  }

  $async.Future<$0.BluetoothStatus> setBluetoothEnabled(
      $grpc.ServiceCall call, $0.SetBluetoothEnabledRequest request);

  $async.Stream<$0.BluetoothEvent> streamBluetoothEvents_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async* {
    yield* streamBluetoothEvents($call, await $request);
  }

  $async.Stream<$0.BluetoothEvent> streamBluetoothEvents(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.CommandResponse> startPairing_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return startPairing($call, await $request);
  }

  $async.Future<$0.CommandResponse> startPairing(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.CommandResponse> cancelPairing_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return cancelPairing($call, await $request);
  }

  $async.Future<$0.CommandResponse> cancelPairing(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.CommandResponse> confirmPairing_Pre($grpc.ServiceCall $call,
      $async.Future<$0.ConfirmPairingRequest> $request) async {
    return confirmPairing($call, await $request);
  }

  $async.Future<$0.CommandResponse> confirmPairing(
      $grpc.ServiceCall call, $0.ConfirmPairingRequest request);

  $async.Future<$0.PairedDevices> listPairedDevices_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return listPairedDevices($call, await $request);
  }

  $async.Future<$0.PairedDevices> listPairedDevices(
      $grpc.ServiceCall call, $0.Empty request);

  $async.Future<$0.CommandResponse> removePairedDevice_Pre(
      $grpc.ServiceCall $call,
      $async.Future<$0.RemovePairedDeviceRequest> $request) async {
    return removePairedDevice($call, await $request);
  }

  $async.Future<$0.CommandResponse> removePairedDevice(
      $grpc.ServiceCall call, $0.RemovePairedDeviceRequest request);

  $async.Future<$0.CommandResponse> controlPhone_Pre($grpc.ServiceCall $call,
      $async.Future<$0.ControlPhoneRequest> $request) async {
    return controlPhone($call, await $request);
  }

  $async.Future<$0.CommandResponse> controlPhone(
      $grpc.ServiceCall call, $0.ControlPhoneRequest request);

  $async.Future<$0.PhoneTrack> getPhoneTrack_Pre(
      $grpc.ServiceCall $call, $async.Future<$0.Empty> $request) async {
    return getPhoneTrack($call, await $request);
  }

  $async.Future<$0.PhoneTrack> getPhoneTrack(
      $grpc.ServiceCall call, $0.Empty request);
}
