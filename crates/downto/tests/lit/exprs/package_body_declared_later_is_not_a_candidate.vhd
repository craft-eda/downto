-- In a package body, a body of a new F declared after a call is not yet a
-- candidate there (LRM 12.2). Both reference tools accept the design.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package body t.vhd
-- CHECK: f(1) : std.standard.integer via work.p.f
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type my_int is range 0 to 100;
  function f (x : integer) return integer;
end package;
package body p is
  function f (x : integer) return integer is begin return x; end function;
  constant c : integer := f(1);
  function f (x : my_int) return integer is begin return 2; end function;
end package body;
