-- A null slice associates no element, and a value without elements gives them no
-- index range: that of the other parts stands (LRM 5.3.2.2 e, 6.5.7.1).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT: constant none : words(1 to 0)(0 to 7) = () (1 to 0)
-- CHECK-NEXT: u: work.leaf(rtl)
-- CHECK-NEXT: generic g : words(0 to 1)(0 to 1) = ("01" (0 to 1), "11" (0 to 1)) (0 to 1)
-- CHECK-NOT: error[
-- CHECK-NOT: warning[
-- FILE: t.vhd
package p is
  type words is array (natural range <>) of bit_vector;
end package;
use work.p.all;
entity leaf is
  generic (g : words(0 to 1)(open));
end entity;
architecture rtl of leaf is
begin
end architecture;
use work.p.all;
entity top is
end entity;
architecture rtl of top is
  constant none : words(1 to 0)(0 to 7) := (others => (others => '0'));
begin
  u : entity work.leaf generic map (g(1 to 0) => none, g(0) => "01", g(1) => "11");
end architecture;
