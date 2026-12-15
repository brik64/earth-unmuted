# Earth, Unmuted: experiment

## Question and bounded contract

Decode miniSEED and align a seismic waveform across stations for visual and audio replay.

Current scope is the documented EU01 fixture frame, exact integer samples, shared sample rate, shared start time and station uniqueness. EU01 is not miniSEED.

## Reference

Compare timestamps and exact decoded samples with an independently pinned reader.

## Negative control

A duplicate record or invalid sample rate must not silently shift time.

Pin runtime, source, input hashes, tolerances and observable obligations before measurement. Retain all unresolved obligations in the denominator. Compare source evolution against generated PCD with independent references and a holdout. Record CLI/motor versions and per-case outcomes. No manually authored PCD or fallback to the original for claimed automated coverage. No universal claims. A separately reviewed miniSEED adapter and seismic interpretation remain planned.
