import 'dart:async';
import 'dart:io';

import 'package:carnine_frontend/features/bluetooth/data/grpc_bluetooth_backend.dart';
import 'package:carnine_frontend/app/carnine_app.dart';
import 'package:carnine_frontend/features/controls/data/controls_repository.dart';
import 'package:carnine_frontend/app/ui_readiness.dart';
import 'package:carnine_frontend/app/ui_ready_detector.dart';
import 'package:carnine_frontend/core/app_version.dart';
import 'package:carnine_frontend/core/logging/app_logging.dart';
import 'package:carnine_frontend/core/platform/app_window.dart';
import 'package:carnine_frontend/core/platform/power_supply_hold.dart';
import 'package:carnine_frontend/data/services/carnine_grpc_service.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:logging/logging.dart';

// build_pi.sh stamps the version into the two defaults below, so they stay
// here, in main.dart, and are handed to [AppVersion] at start.
const _carnineVersion = String.fromEnvironment(
  'CARNINE_VERSION',
  defaultValue: 'unknown',
);
const _carnineBuildVersion = String.fromEnvironment(
  'CARNINE_BUILD_VERSION',
  defaultValue: _carnineVersion,
);

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();

  await AppWindow.ensureConfigured();
  await AppLogging.initialize();

  AppVersion.initialize(version: _carnineVersion, build: _carnineBuildVersion);
  AppLogging.frontend.info(
    'Frontend app started; version=$_carnineVersion build=$_carnineBuildVersion',
  );
  final backend = CarnineGrpcService();
  // The power supply's service mode (#233): held by "Beenden", let go here.
  final powerSupplyHold = PowerSupplyHold(
    setServiceMode: backend.setPowerSupplyServiceMode,
  );
  AppWindow.powerSupplyHold = powerSupplyHold;
  runApp(
    CarnineApp(
      uiStateStore: backend,
      cameraSettingsStore: backend,
      exitPasswordStore: backend,
      announcementSettingsStore: backend,
      mapFollowZoomStore: backend,
      trafficSettingStore: backend,
      laneGuidanceStore: backend,
      displayBrightnessStore: backend,
      installValuesStore: backend,
      licenseSource: backend,
      controlsRepository: GrpcControlsRepository(),
      bluetoothBackend: GrpcBluetoothBackend(),
    ),
  );

  // Readiness is reported with the first frame on screen (#37): systemd's
  // READY, the end of the boot logo and the amplifier relay wait for it.
  final binding = SchedulerBinding.instance;
  UiReadyDetector(
    addTimingsCallback: binding.addTimingsCallback,
    removeTimingsCallback: binding.removeTimingsCallback,
    // After the readiness, which waits for a backend that is still
    // starting; one that just started has the service mode off anyway.
    onReady: () => unawaited(
      _reportUiReady().then((_) => powerSupplyHold.releaseAtStart()),
    ),
  ).start();
}

Future<void> _reportUiReady() async {
  await UiReadinessReporter(
    reportToBackend: CarnineGrpcService().reportUiReady,
    notifySystemd: _notifySystemdReady,
  ).report();
}

Future<void> _notifySystemdReady() async {
  if (Platform.environment.containsKey('NOTIFY_SOCKET')) {
    await Process.run('/usr/bin/systemd-notify', [
      '--ready',
      '--status=Carnine UI ready',
    ]);
  } else {
    Logger(
      'CarnineGrpcService',
    ).warning('UI readiness reported to backend, but NOTIFY_SOCKET is not set');
  }
}
