-- Type conversions between numeric types and between closely related
-- array types (LRM 9.3.6), and qualified expressions (9.3.5). NVC 1.23.1
-- and GHDL 6.1.0 report the same values and bounds.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   type work.p.small = range -8 to 7
-- CHECK-NEXT:   type work.p.word = array (<>)
-- CHECK-NEXT:   constant work.p.i_to_r = 3.0
-- CHECK-NEXT:   constant work.p.r_to_i = -1
-- CHECK-NEXT:   constant work.p.i_to_i = 7
-- CHECK-NEXT:   constant work.p.u_conv = 5.0
-- CHECK-NEXT:   constant work.p.a_conv = "101" (0 to 2)
-- CHECK-NEXT:   constant work.p.q = 5
-- CHECK-NEXT:   constant work.p.q_str = "ab" (1 to 2)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type small is range -8 to 7;
  type word is array (natural range <>) of bit;
  constant i_to_r : real := real(3);
  constant r_to_i : integer := integer(-0.5);
  constant i_to_i : small := small(7);
  constant u_conv : real := real(2.5 * 2);
  constant a_conv : bit_vector := bit_vector(word'("101"));
  constant q : natural := natural'(5);
  constant q_str : string := string'("ab");
end package;
