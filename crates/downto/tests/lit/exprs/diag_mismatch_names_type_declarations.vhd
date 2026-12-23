-- A type mismatch names the declaration of the required type, then that of
-- the type of the expression, where the design declares them, as related
-- sites; a type of the bundled libraries, here INTEGER, has none. A
-- condition of the wrong type names the declaration of its type.
-- RUN: not downto exprs b.vhd a.vhd 2>&1 | FileCheck %s
-- CHECK: a.vhd:72..73: error[DT0302]: expression of type bytes where type bits is required
-- CHECK-NEXT: a.vhd:33..37: note: required type declared here
-- CHECK-NEXT: b.vhd:18..23: note: type of the expression declared here
-- CHECK-NEXT: a.vhd:95..96: error[DT0302]: expression of type bytes where type integer is required
-- CHECK-NEXT: b.vhd:18..23: note: type of the expression declared here
-- CHECK-NEXT: a.vhd:{{[0-9]+}}..{{[0-9]+}}: error[DT0302]: a condition of type bytes
-- CHECK-NEXT: b.vhd:18..23: note: type of the expression declared here
-- CHECK-NOT: note
-- FILE: b.vhd
package p is type Bytes is range 0 to 7; constant n:Bytes:=2; end;
-- FILE: a.vhd
use work.p.all; entity e is type Bits is range 0 to 7; constant m:Bits:=n; constant q:integer:=n; end; architecture x of e is begin process begin if n then end if; wait; end process; end;
