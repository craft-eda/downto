-- An assignment that has an error is unknown with that error as the reason,
-- and so is what reads an alias elaboration stopped at. An index outside the
-- range is an error only when the statement is executed, and the name is given
-- as it is (DS-9, DS-12, LRM 6.6.2, 8.4, 11.6).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 3: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 4: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: unknown 0: what the assignment does: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch is not declared
-- CHECK-NEXT: unknown 1: what the assignment does: error, DT0206 at t.vhd:{{[0-9.]+}}: missing is not declared
-- CHECK-NEXT: unknown 2: a name of the sensitivity list: error, DT0406 at t.vhd:{{[0-9.]+}}: slice 7 downto 6 is outside the index range 3 downto 0 (in instance :top)
-- CHECK-NEXT: unknown 3: the value assigned: error, DT0406 at t.vhd:{{[0-9.]+}}: slice 7 downto 6 is outside the index range 3 downto 0 (in instance :top)
-- CHECK-NEXT: port v : in type 2, unresolved at
-- CHECK-NEXT: signal q1 : type 1, unresolved at
-- CHECK-NEXT: signal q2 : type 1, unresolved at
-- CHECK-NEXT: signal q3 : type 1, unresolved at
-- CHECK-NEXT: signal r1 : type 1, unresolved at
-- CHECK-NEXT: signal r2 : type 1, unresolved at
-- CHECK-NEXT: block 1 g in 0: for generate, i : type 3 = 3 at
-- CHECK-NEXT: process in block 0: assignment on unknown 0 at
-- CHECK-NEXT: unknown 0
-- CHECK-NEXT: process in block 0: assignment on unknown 1 at
-- CHECK-NEXT: unknown 1
-- CHECK-NEXT: process in block 0: assignment on unknown 2 at
-- CHECK-NEXT: r1 <= unknown 3
-- CHECK-NEXT: process in block 1: assignment on v(4), r2 at
-- CHECK-NEXT: if false
-- CHECK-NEXT: q3 <= v(4)
-- CHECK-NEXT: else
-- CHECK-NEXT: q3 <= r2
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0406]: slice 7 downto 6 is outside the index range 3 downto 0 (in instance :top)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: nosuch is not declared
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0206]: missing is not declared
-- FILE: t.vhd
entity top is
  port (v : in bit_vector(3 downto 0));
end entity;
architecture rtl of top is
  alias wrong is v(7 downto 6);
  signal q1, q2, q3, r1, r2 : bit;
begin
  q1 <= nosuch;
  q2 <= '0' when missing else r2;
  r1 <= wrong(6);
  g : for i in 3 to 3 generate
    q3 <= v(i + 1) when i < 3 else r2;
  end generate;
end architecture;
