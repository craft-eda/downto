-- Under --strict, function bodies whose specifications repeat those of
-- their declarations, pure, impure or neither, report nothing (LRM 4.3,
-- 4.10).
-- RUN: downto bind --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: 379..380 x -> work.p(body).h.x@parameter
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  pure function f (x : integer) return integer;
  function g (x : integer) return integer;
  impure function h (x : integer) return integer;
end;
package body p is
  pure function f (x : integer) return integer is begin return x; end;
  function g (x : integer) return integer is begin return x; end;
  impure function h (x : integer) return integer is begin return x; end;
end;
