command: ociobakelut --inputspace ACEScg --outputspace srgb_tx --shaperspace ACEScct --shapersize 1024 --cubesize 17 --format resolve_cube resolve_shaper_3d_17.cube
environment: OCIO=ocio://default
config: cg-config-v5.0.0_aces-v2.1_ocio-v2.6, built into OpenColorIO 2.6.0
ocio_version: 2.6.0
sha256: 68e7d7eca35d18641a53f05234f493bad5a15cb602ae27b8dc800d26d77fd768
produced_by: the pinned container (CI run, linux x86_64)
host_differs: yes
