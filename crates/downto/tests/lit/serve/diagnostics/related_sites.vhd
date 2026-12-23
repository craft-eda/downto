-- A client that takes related information gets the notes of a diagnostic
-- as batch eval prints them: each copy of a duplicate unit names the other.
-- RUN: downto serve session | FileCheck %s
-- CHECK: publish a.vhd v1 none
-- CHECK-NEXT: publish a.vhd v1
-- CHECK-NEXT: 0:8-0:9 error DT0201
-- CHECK-NEXT: note b.vhd 0:8-0:9
-- CHECK: publish b.vhd v1
-- CHECK-NEXT: 0:8-0:9 error DT0201
-- CHECK-NEXT: note a.vhd 0:8-0:9
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize {"capabilities":{"textDocument":{"publishDiagnostics":{"relatedInformation":true}}}}
open a.vhd
open b.vhd
-- FILE: a.vhd
package p is end;
-- FILE: b.vhd
package p is end;
