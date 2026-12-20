package widths is
  type Bytes is range 0 to 7;
  type Bits is range 0 to 7;
  constant n : Bytes := 2;
  constant m : Bits := n;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: Literal : Bytes
-- CHECK: Unresolved : Bits
-- CHECK: error[DT0302]
-- CHECK: note: expected type declared here
-- CHECK: note: candidate result type declared here
