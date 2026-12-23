-- A type mismatch in a.vhd names the declarations of the required type in
-- a.vhd and of the expression's type in b.vhd as related information, for
-- a client that declares it, as batch eval reports them.
-- RUN: downto serve session | FileCheck %s
-- CHECK: publish a.vhd v1
-- CHECK-NEXT: 0:72-0:73 error DT0302 expression of type bytes where type bits is required
-- CHECK-NEXT: note a.vhd 0:33-0:37 required type declared here
-- CHECK-NEXT: note b.vhd 0:18-0:23 type of the expression declared here
-- CHECK: batch agrees
-- FILE: session
initialize {"capabilities":{"textDocument":{"publishDiagnostics":{"relatedInformation":true}}}}
open b.vhd
open a.vhd
-- FILE: b.vhd
package p is type Bytes is range 0 to 7; constant n:Bytes:=2; end;
-- FILE: a.vhd
use work.p.all; entity e is type Bits is range 0 to 7; constant m:Bits:=n; end;
