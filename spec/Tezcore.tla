---------------------------- MODULE Tezcore ----------------------------
(*
Goal: Verify protocol design transports data from sender to receiver as-is nothing more, nothing less despite packet loss, duplication, reordering
Model: Packet can be in any 3 stages at any time: sender, inflight (acts as abstracted network), receiver.
       Actions transition packet from one stage to another or perform operation: Send(p), Deliver(p), Lose(p), Duplicate(p).
       The network faults are modeled as follows:
        1. Packet loss - Lose(p) loses any undelivered packet
        2. Packet duplication - Duplicate(p) duplicates any packet in inflight stage
        3. Packet reordering - Deliver(p) doesn't require packet to be at front of inflight

Verified properties:
* DELIVERED_PACKETS_IS_PREFIX_OF_INTENDED_PACKETS (safety property) - at any time, delivered packets must be starting part of intended packets, even yet incomplete (e.g. <1,2> is start of <1,2,3,4>)
* EVENTUALLY_DELIVER_INTENDED_DATA (liveness property) - delivered packets eventually must be equal to intended packets (e.g. <1,2,3,4> = <1,2,3,4>)

Assumptions:
* The same packet can't be lost forever
* The same packet is not left as unsent forever

Simplifications:
* Only 6 distinct packets are checked
* Cases with more than 4 packets inflight at a time are never checked to avoid infinite state generation
* Duplicate(p) only works when at least one undelivered packet is inflight to avoid filling inflight
* Lose(p) is never enabled for duplicates that are already delivered but left inflight
* Sender knows a packet is delivered instantly and removes it from its buffer. Timeouts, syn & acks are not included
* Deliver(p) is enabled only for next expected packet. In real world, buffering is used for out of order packets
* Packets are modeled as sequence of numbers representing uniqueness of a packet, not to be confused with actual data or number of bytes
*)

EXTENDS Integers, Sequences, FiniteSets


CONSTANTS intended_packets

VARIABLES sender, inflight, receiver

vars ≜ ⟨sender, inflight, receiver⟩

Init ≜ ∧ sender = intended_packets
       ∧ inflight = ⟨⟩
       ∧ receiver = ⟨⟩


RemoveValueOnce(s, v) ≜
    LET IndexOfValue ≜ CHOOSE i ∈ DOMAIN s: s[i] = v
    IN SubSeq(s, 1, IndexOfValue - 1) ∘ SubSeq(s, IndexOfValue + 1, Len(s))


ExistsInSeq(s, v) ≜ ∃ i ∈ DOMAIN s : s[i] = v

          \* don't resend if it's still inflight or is received
Send(p) ≜ ∧ ¬ExistsInSeq(inflight, p)
          ∧ ¬ExistsInSeq(receiver, p)
          ∧ inflight' = inflight ∘ ⟨p⟩
          ∧ UNCHANGED ⟨receiver, sender⟩ \* the packet is not yet removed from sender until delivered

Deliver(p) ≜ ∧ ExistsInSeq(inflight, p)
             ∧ Len(intended_packets) > Len(receiver) \* prevent index out of range error in condition below
             ∧ SubSeq(intended_packets, 1, Len(receiver) + 1) = receiver ∘ ⟨p⟩ \* if packet is the expected next packet
             ∧ receiver' = receiver ∘ ⟨p⟩
             ∧ sender' = RemoveValueOnce(sender, p)
             ∧ inflight' = RemoveValueOnce(inflight, p)


Lose(p) ≜ ∧ ExistsInSeq(inflight, p)
          \* if it's already delivered then there's no point losing it inflight.
          \* This is also why old inflight copies of delivered packets are not lost.
          ∧ ¬ExistsInSeq(receiver, p)
          ∧ inflight' = RemoveValueOnce(inflight, p)
          ∧ UNCHANGED ⟨sender, receiver⟩

Duplicate(p) ≜ ∧ ExistsInSeq(inflight, p)
               \* avoid filling inflight up to limit if it doesn't contain undelivered packet
               ∧ (∃ i ∈ DOMAIN inflight: ExistsInSeq(sender, inflight[i]) ∧ ¬ExistsInSeq(receiver, inflight[i]))
               ∧ inflight' = inflight ∘ ⟨p⟩
               ∧ UNCHANGED ⟨receiver, sender⟩


Next ≜ ∃ i ∈ DOMAIN intended_packets : Send(intended_packets[i]) ∨ Deliver(intended_packets[i]) ∨ Lose(intended_packets[i]) ∨ Duplicate(intended_packets[i])

Spec ≜ ∧ Init
       ∧ □[Next]_vars
       \* Strong fairness is used to avoid Send <-> Lose loop
       ∧ ∀ i ∈ DOMAIN intended_packets: SF_vars(Send(intended_packets[i])) ∧ SF_vars(Deliver(intended_packets[i]))


DELIVERED_PACKETS_IS_PREFIX_OF_INTENDED_PACKETS ≜ SubSeq(intended_packets, 1, Len(receiver)) = receiver

EVENTUALLY_DELIVER_INTENDED_DATA ≜ ◇□(intended_packets = receiver)

INFLIGHT_LIMIT ≜ Len(inflight) <= 4


MC_intended_packets == <<1, 2, 3, 4, 5, 6>>

=========================================================================
