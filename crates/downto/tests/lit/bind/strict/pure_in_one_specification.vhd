-- The reserved word pure in only one of the specifications of a function
-- body and of its declaration is DT0905 (LRM 4.3, 4.10), accepted silently
-- by default. A body that adds impure does not conform in either mode
-- (DT0221).
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: 372..373 x -> work.p(body).h.x@parameter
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
