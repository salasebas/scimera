# Third-Party Notices

This project uses existing SCIM implementations as design references. No source
files of those implementations have been copied into `src/`. Some compatibility
JSON fixtures under `fixtures/vendors/` and reference fixtures under
`fixtures/reference/scim_v2/` are copied from referenced MIT-licensed test data
and attributed below.

## scim_v2

Design reference: `scim_v2`  
Original project: <https://github.com/ShiftControl-io/scim-v2-rust>  
Original license: MIT  
Original copyright: Copyright (c) [2024] [Shift Control Pte. Ltd.]

Copied material: compatibility JSON fixtures in `fixtures/vendors/` and PATCH
operation reference fixtures in `fixtures/reference/scim_v2/patch_operations/`.

## scim-server

Design reference: `scim-server`  
Original project: <https://github.com/pukeko37/scim-server>  
Original license: MIT  
Original copyright: Copyright (c) 2025 Andrew Bowers

## RustAuth

Design reference: RustAuth SCIM implementation  
Original project: <https://github.com/salasebas/rustauth>  
Original license: MIT  
Original copyright: Copyright (c) 2026 RustAuth contributors

## RFC 7643

Original text: <https://www.rfc-editor.org/rfc/rfc7643.html>  
Original license: Simplified BSD License, for Code Components  
Original copyright: Copyright (c) 2015 IETF Trust and the persons identified as
authors of the code. All rights reserved.

Copied material: `fixtures/rfc7643/published_discovery.json` holds the JSON of
sections 8.5 to 8.7, with line wraps inside strings removed. The attribute
descriptions in `src/v2/schema/standard/` and `src/v2/schema/standard.rs` come
from section 8.7. Those for pagination and security events follow
[RFC 9865](https://www.rfc-editor.org/rfc/rfc9865.html#section-4) and
[RFC 9967](https://www.rfc-editor.org/rfc/rfc9967.html#section-4).

## Simplified BSD License Text

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

- Redistributions of source code must retain the above copyright notice, this
  list of conditions and the following disclaimer.
- Redistributions in binary form must reproduce the above copyright notice,
  this list of conditions and the following disclaimer in the documentation
  and/or other materials provided with the distribution.
- Neither the name of Internet Society, IETF or IETF Trust, nor the names of
  specific contributors, may be used to endorse or promote products derived
  from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE LIABLE FOR
ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON
ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

## MIT License Text

Permission is hereby granted, free of charge, to any person obtaining a copy
of software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies
of the Software, and to permit persons to whom the Software is furnished to do
so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
