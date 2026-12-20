-- The scope of a use clause in a block ends with the block (LRM 12.2, 12.4).
-- RUN: not downto bind --unit work.e e.vhd 2>&1 | FileCheck %s
-- CHECK: 176..177 c -> work.p.c@constant
-- CHECK: 199..200 c -> unresolved
-- CHECK: e.vhd:199..200: error[DT0206]: c is not declared
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  constant c : bit := '1';
end package;
entity e is
end entity;
architecture a of e is
  signal s : bit;
begin
  b : block is
    use work.p.all;
  begin
    s <= c;
  end block;
  s <= c;
end architecture;
