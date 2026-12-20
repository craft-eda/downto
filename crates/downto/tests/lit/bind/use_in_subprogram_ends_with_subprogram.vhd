-- The scope of a use clause in a subprogram body ends with that body
-- (LRM 12.4, 12.2), so c is not visible in the enclosing architecture.
-- RUN: not downto bind --unit work.e e.vhd 2>&1 | FileCheck %s
-- CHECK: 166..167 c -> work.p.c@constant
-- CHECK: 205..206 c -> unresolved
-- CHECK: e.vhd:205..206: error[DT0206]: c is not declared
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  constant c : bit := '1';
end package;
entity e is
end entity;
architecture a of e is
  function f return bit is
    use work.p.all;
  begin
    return c;
  end function;
  signal s : bit := c;
begin
end architecture;
