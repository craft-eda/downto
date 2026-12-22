-- Under --strict, the reserved word pure in only one of the specifications
-- of a function body and of its declaration is DT0905: the two are not the
-- same sequence of lexical elements, and 4.10 allows no variation for it
-- (LRM 4.3, 4.10). A body that adds impure stays DT0221.
-- RUN: not downto bind --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: 372..373 x -> work.p(body).h.x@parameter
-- CHECK-NEXT: t.vhd:181..182: error[DT0905]: the body of f differs from its declaration only by the reserved word pure, so the two specifications do not conform (LRM 4.3, 4.10)
-- CHECK-NEXT: t.vhd:29..30: note: declared here
-- CHECK-NEXT: t.vhd:252..253: error[DT0905]: the body of g differs from its declaration only by the reserved word pure, so the two specifications do not conform (LRM 4.3, 4.10)
-- CHECK-NEXT: t.vhd:72..73: note: declared here
-- CHECK-NEXT: t.vhd:325..326: error[DT0221]: the body of h does not conform to its declaration
-- CHECK-NEXT: t.vhd:115..116: note: declared here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  pure function f (x : integer) return integer;
  function g (x : integer) return integer;
  function h (x : integer) return integer;
end;
package body p is
  function f (x : integer) return integer is begin return x; end;
  pure function g (x : integer) return integer is begin return x; end;
  impure function h (x : integer) return integer is begin return x; end;
end;
