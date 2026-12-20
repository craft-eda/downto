-- A potentially visible declaration is not made directly visible within the
-- immediate scope of a homograph (LRM 12.4 a), so the architecture's c wins
-- over both conflicting imports.
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: 232..233 c -> work.e(a).c@constant
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  constant c : bit := '1';
end package;
package q is
  constant c : bit := '0';
end package;
use work.p.all;
use work.q.all;
entity e is
end entity;
architecture a of e is
  constant c : bit := '1';
  signal s : bit := c;
begin
end architecture;
