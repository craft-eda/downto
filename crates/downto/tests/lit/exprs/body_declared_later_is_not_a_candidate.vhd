-- A subprogram body is a candidate only after its declaration (LRM 12.2):
-- F of MY_INT, declared after the call, does not make F(1) ambiguous.
-- Both reference tools accept the design.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK: f(1) : std.standard.integer via work.e(a).f[1]
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is end;
architecture a of e is
  type my_int is range 0 to 100;
  function f (x : integer) return integer is begin return x; end function;
  constant c : integer := f(1);
  function f (x : my_int) return integer is begin return 2; end function;
begin
end;
