-- A map of a binding indication that lacks an actual leaves the generic (u1)
-- or the association of the port (u2) unknown because of that syntax error
-- (DS-12, LRM 7.3.2.1).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: unknown 0: the value of generic n: error, DT0101 at t.vhd:{{[0-9.]+}}: expected an expression
-- CHECK-NEXT: generic n : type 0 = unknown 0 at
-- CHECK-NEXT: port d : in type 1, unresolved at
-- CHECK-NEXT: port q : out type 1, unresolved at
-- CHECK: unit 1: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: generic n : type 0 = 1 at
-- CHECK-NEXT: port d : in type 1, unresolved at
-- CHECK-NEXT: port q : out type 1, unresolved at
-- CHECK: unit 2: work.top(a)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: unknown 0: the actual of port d of instance u2: error, DT0101 at t.vhd:{{[0-9.]+}}: expected an expression
-- CHECK-NEXT: signal b : type 0, unresolved at
-- CHECK-NEXT: signal q : type 0, unresolved at
-- CHECK-NEXT: instance u1 in block 0: unit 0 [component work.top(a).c] at
-- CHECK-NEXT: port 0 => b
-- CHECK-NEXT: port 1 => open
-- CHECK-NEXT: instance u2 in block 0: unit 1 [component work.top(a).c] at
-- CHECK-NEXT: port 0 => unknown 0
-- CHECK-NEXT: port 1 => open
-- FILE: t.vhd
entity leaf is
  generic (n : integer := 2);
  port (d : in bit; q : out bit);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture a of top is
  component c is
    port (d : in bit; q : out bit);
  end component;
  for u1 : c use entity work.leaf generic map (n => );
  for u2 : c use entity work.leaf generic map (n => 1) port map (d => , q => q);
  signal b, q : bit;
begin
  u1 : c port map (d => b);
  u2 : c port map (d => b);
end architecture;
