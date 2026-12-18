import 'package:carnine_frontend/features/bluetooth/presentation/phone_player.dart';
import 'package:carnine_frontend/features/media/presentation/media_controller.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/player/player_core.dart';
import 'package:carnine_frontend/features/media/presentation/widgets/player/queue_sidebar.dart';
import 'package:flutter/material.dart';

class PlayerPage extends StatelessWidget {
  const PlayerPage({required this.controller, this.phone, super.key});

  final MediaController controller;

  /// The connected phone; while the backend plays it, the player shows it
  /// instead of the own music (#284).
  final PhonePlayer? phone;

  @override
  Widget build(BuildContext context) {
    final phone = this.phone;
    return ListenableBuilder(
      listenable: phone == null
          ? controller.player
          : Listenable.merge([controller.player, phone]),
      builder: (context, child) {
        final activePhone = phone != null && phone.isSourceOf(controller.player)
            ? phone
            : null;
        return Row(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Expanded(
              child: PlayerCore(
                controller: controller.player,
                audio: controller.audio,
                isQueueExpanded: controller.isQueueExpanded,
                phone: activePhone,
              ),
            ),
            QueueSidebar(
              controller: controller,
              player: controller.player,
              phone: activePhone,
            ),
          ],
        );
      },
    );
  }
}
