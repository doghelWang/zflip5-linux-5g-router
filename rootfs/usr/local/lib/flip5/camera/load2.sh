#!/bin/bash
# camera, step 2: picture path. Run load1.sh first
M=/usr/local/lib/flip5/camera/media; dmesg -w > /run/flip5-camera-step2.log & D=$!
for m in videobuf2/videobuf2-common videobuf2/videobuf2-memops videobuf2/videobuf2-v4l2 videobuf2/videobuf2-dma-sg videobuf2/videobuf2-dma-contig camss/qcom-camss ../isp/b5q_isp_ov; do n=$(basename $m); grep -q "^${n//-/_} " /proc/modules && continue; echo "loading $n"; sync; insmod $M/$m.ko || { echo "failed: $m"; break; }; sleep .05; done
sleep .5; kill $D; sync
