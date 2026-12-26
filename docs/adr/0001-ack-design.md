# 0001: Ack design

### Status: Accepted - Date: 2026-12-24

## Context
### How do we send data from sender to receiver?
The data to be sent from sender to receiver is split into chunks so each packet being sent fits the limit of 2000 bytes per packet. So after dividing one large data into multiple small-sized packets we put a sequence number (4 Bytes BE) onto them which refers to byte offsets of the data, so that we can know that the packet belongs to the particular position in original data and we could construct it back to its original state at the receiver side. After receiver receives a packet that's part of one arbitrary sized data, it'll need to let the sender know this particular packet is delivered successfully by sending back the ack packet with a ack number (4 Bytes BE) specified in its header so that sender stops retransmitting that particular received packet afterwards.

### Decisions below are made considering following constraints:
1. Network may be unreliable, so packet reordering, loss, duplications may happen as a result of it.
2. There's only one ack number header in a packet, which can be only one 4 byte number.
3. As the project is in the early stages, the decisions that simplify development and debugging processes are preferred more, even if it's less efficient.


## Decision
The decision is made to go from a simple way so it's easier to reason about it, and then optionally improve some parts piece by piece. Here are the decided items related to ack design:
1. Ack number is per-chunk, not cumulative - to keep things simple to reason about, and avoiding unnecessary packet duplicates because of cumulative acks
2. Ack number refers to the seq that's received as is, not the next expected byte or the last byte received - no particular gain was noticed in alternative ways mentioned and it's easy to correlate the same seq number sent by data packet when debugging
3. When duplicate data arrives on receiver side, it'll be dropped and acked again - the previously sent ack packet may have been dropped so to let sender know it's arrived the ack is sent again.
4. Ack is immediately sent without any deliberate wait after the corresponding data packet is arrived at receiver - There's no point in waiting for now as we're not sending data and ack in one packet.


## Consequences
- Possible extra acks per duplicate
- Receiver must remember which seqs it received so far to be able to tell a duplicate packet from a new one
- Sender must resend with the same seq and boundaries
- Per-chunk ack number doesn't cover all previous byte offsets that's received because it's not cumulative, so for every data packet the receiver should send ack separately. As a upside, the sender doesn't have to send some packets that are already present on receiver but it needs to be resent because of cumulative acks
- Development and debugging processes will be simpler
- The ack packets would arrive faster than it would've in delayed ack approach. But as a downside there'll be more moving packets
- Lost ack doesn't cause endless resend

