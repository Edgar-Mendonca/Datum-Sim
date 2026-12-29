# Third-party licences beyond Rust

Written by `scripts/licences.py` (0.9.10). The Rust crates are checked by `cargo deny` (deny.toml). The family's rule is MIT, BSD, Apache or MPL; the accepted exceptions are the owner's decisions, recorded in NOTICE.

| Kind | Package | Version | Licence | Status |
| --- | --- | --- | --- | --- |
| npm | @fontsource/ibm-plex-mono | 5.3.0 | OFL-1.1 | exception: the IBM Plex fonts under the SIL Open Font Licence (fonts, not code) |
| npm | @fontsource/ibm-plex-sans | 5.3.0 | OFL-1.1 | exception: the IBM Plex fonts under the SIL Open Font Licence (fonts, not code) |
| npm | @tweenjs/tween.js | 23.1.3 | MIT | allowed |
| npm | @types/stats.js | 0.17.4 | MIT | allowed |
| npm | @types/three | 0.170.0 | MIT | allowed |
| npm | @types/webxr | 0.5.24 | MIT | allowed |
| npm | @webgpu/types | 0.1.74 | BSD-3-Clause | allowed |
| npm | csstype | 3.2.3 | MIT | allowed |
| npm | fflate | 0.8.3 | MIT | allowed |
| npm | meshoptimizer | 0.18.1 | MIT | allowed |
| npm | seroval | 1.6.12 | MIT | allowed |
| npm | seroval-plugins | 1.6.12 | MIT | allowed |
| npm | solid-js | 1.9.17 | MIT | allowed |
| npm | three | 0.170.0 | MIT | allowed |
| npm | uplot | 1.6.32 | MIT | allowed |
| python | contourpy | 1.4.0 | BSD-3-Clause | allowed |
| python | control | 0.10.2 | BSD-3-Clause | allowed |
| python | cycler | 0.12.1 | BSD | allowed |
| python | fonttools | 4.69.1 | MIT | allowed |
| python | kiwisolver | 1.5.1 | BSD | allowed |
| python | matplotlib | 3.11.2 | PSF-2.0 | exception: the bundled Python runtime: python-control loads it on import (PSF-style licence; owner's decision 2026-12-29) |
| python | numpy | 2.5.4 | BSD-3-Clause AND 0BSD AND MIT AND Zlib AND CC0-1.0 | allowed |
| python | packaging | 26.4 | Apache-2.0 OR BSD-2-Clause | allowed |
| python | pillow | 13.0.0 | MIT-CMU | allowed |
| python | pyparsing | 3.3.4 | MIT | allowed |
| python | python-dateutil | 4.0.0 | BSD-3-Clause | allowed |
| python | scipy | 1.18.1 | BSD | allowed |
| python | tzdata | 2026.6 | Apache-2.0 | allowed |
| python | cpython | 3.13.18 | PSF-2.0 | exception: the bundled Python runtime (owner's decision 2026-12-29) |

**Compiled libraries inside the Python packages** (on the platform this page was written on; the release job checks the Windows runtime itself):

| Package | Library | Licence |
| --- | --- | --- |
| numpy | libgfortran-83c28eba-468e71e5.so.5.0.0 | GPL-3.0 with the GCC Runtime Library Exception |
| numpy | libquadmath-2284e583-a9307bba.so.0.0.0 | GPL-3.0 with the GCC Runtime Library Exception |
| numpy | libscipy_openblas64_-f48b354e.so | see the package's licence files |
| pillow | libXau-154567c4.so.6.0.0 | see the package's licence files |
| pillow | libavif-c6062d5f.so.16.4.2 | see the package's licence files |
| pillow | libbrotlicommon-53534446.so.1.2.0 | see the package's licence files |
| pillow | libbrotlidec-7e5462ba.so.1.2.0 | see the package's licence files |
| pillow | libfreetype-57f805ba.so.6.20.6 | see the package's licence files |
| pillow | libharfbuzz-fb49c9fc.so.0.61450.0 | see the package's licence files |
| pillow | libjpeg-6dc8d115.so.62.4.0 | see the package's licence files |
| pillow | liblcms2-88eaba2f.so.2.0.19 | see the package's licence files |
| pillow | liblzma-de26b416.so.5.8.4 | see the package's licence files |
| pillow | libopenjp2-e530e1bf.so.2.5.4 | see the package's licence files |
| pillow | libpng16-1d1ba958.so.16.58.0 | see the package's licence files |
| pillow | libsharpyuv-0066295b.so.0.1.2 | see the package's licence files |
| pillow | libtiff-20b7e810.so.6.3.0 | see the package's licence files |
| pillow | libwebp-51b0b3f7.so.7.2.0 | see the package's licence files |
| pillow | libwebpdemux-9fe2abcc.so.2.0.17 | see the package's licence files |
| pillow | libwebpmux-8fb1c9f6.so.3.1.2 | see the package's licence files |
| pillow | libxcb-9065bb12.so.1.1.0 | see the package's licence files |
| pillow | libzstd-40ad5e7e.so.1.5.7 | see the package's licence files |
| scipy | libgfortran-040039e1-0352e75f.so.5.0.0 | GPL-3.0 with the GCC Runtime Library Exception |
| scipy | libgfortran-83c28eba.so.5.0.0 | GPL-3.0 with the GCC Runtime Library Exception |
| scipy | libquadmath-2284e583.so.0.0.0 | GPL-3.0 with the GCC Runtime Library Exception |
| scipy | libquadmath-96973f99-934c22de.so.0.0.0 | GPL-3.0 with the GCC Runtime Library Exception |
| scipy | libscipy_openblas-5f890258.so | see the package's licence files |
