#!/bin/bash
# camera, step 1: sensor only (no picture path)
M=/usr/local/lib/flip5/camera/media; cd /; for m in mc/mc v4l2-core/videodev v4l2-core/v4l2-async v4l2-core/v4l2-fwnode v4l2-core/v4l2-cci power/b5q_s2mpb03 ../ov/b5q_cam_ov sensor/imx258; do n=$(basename $m); grep -q "^${n//-/_} " /proc/modules && continue; sync; insmod $M/$m.ko || { echo "failed: $m"; exit 1; }; done
