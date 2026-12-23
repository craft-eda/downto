-- A frame the server cannot read ends the session: here a Content-Length
-- with a sign. The stream cannot be resynchronised, so messages after it
-- are never read, and the change before it is still published.
-- RUN: downto serve session | FileCheck %s
-- CHECK: publish a.vhd v1 none
-- CHECK-NEXT: failed InvalidData
-- CHECK-NEXT: batch agrees
-- CHECK-NOT: reply
-- FILE: session
initialize
open a.vhd
frame "Content-Length: +2\r\n\r\n{}"
request 1 shutdown
-- FILE: a.vhd
entity e is end;
