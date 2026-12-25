-- A generic without an actual cites the report that says so (u1, u5), else
-- the error in the map because of which none does: a wrong formal (u2), an
-- association that is none (u3) or a second one (u6). An actual that is there
-- although the map is not complete is taken (u4). No other error of the
-- statement is a reason (DS-12, LRM 6.5.6.2, 6.5.7.2).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: unknown 0: the value of generic n: error, DT0351 at t.vhd:{{[0-9.]+}}: generic n has no actual and no default (LRM 6.5.6.2)
-- CHECK-NEXT: unknown 1: the subtype of signal s: error, DT0351 at t.vhd:{{[0-9.]+}}: generic n has no actual and no default (LRM 6.5.6.2)
-- CHECK-NEXT: generic n : type 0 = unknown 0 at
-- CHECK-NEXT: port i : in type 1, unresolved at
-- CHECK-NEXT: port j : in type 1, unresolved = '0' at
-- CHECK-NEXT: signal s : unknown 1, unresolved at
-- CHECK: unit 1: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: unknown 0: the value of generic n: error, DT0219 at t.vhd:{{[0-9.]+}}: m is not a formal of entity work.leaf
-- CHECK-NEXT: unknown 1: the subtype of signal s: error, DT0219 at t.vhd:{{[0-9.]+}}: m is not a formal of entity work.leaf
-- CHECK-NEXT: generic n : type 0 = unknown 0 at
-- CHECK-NEXT: port i : in type 1, unresolved at
-- CHECK-NEXT: port j : in type 1, unresolved = '0' at
-- CHECK-NEXT: signal s : unknown 1, unresolved at
-- CHECK: unit 2: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: unknown 0: the value of generic n: error, DT0206 at t.vhd:{{[0-9.]+}}: n is not declared
-- CHECK-NEXT: unknown 1: the subtype of signal s: error, DT0206 at t.vhd:{{[0-9.]+}}: n is not declared
-- CHECK-NEXT: generic n : type 0 = unknown 0 at
-- CHECK-NEXT: port i : in type 1, unresolved at
-- CHECK-NEXT: port j : in type 1, unresolved = '0' at
-- CHECK-NEXT: signal s : unknown 1, unresolved at
-- CHECK: unit 3: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 2 range 2 downto 0) of type 1
-- CHECK-NEXT: generic n : type 0 = 2 at
-- CHECK-NEXT: port i : in type 1, unresolved at
-- CHECK-NEXT: port j : in type 1, unresolved = '0' at
-- CHECK-NEXT: signal s : type 3, unresolved at
-- CHECK: unit 4: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: unknown 0: the value of generic n: error, DT0352 at t.vhd:{{[0-9.]+}}: generic n is associated more than once (LRM 6.5.7.2)
-- CHECK-NEXT: unknown 1: the subtype of signal s: error, DT0352 at t.vhd:{{[0-9.]+}}: generic n is associated more than once (LRM 6.5.7.2)
-- CHECK-NEXT: generic n : type 0 = unknown 0 at
-- CHECK-NEXT: port i : in type 1, unresolved at
-- CHECK-NEXT: port j : in type 1, unresolved = '0' at
-- CHECK-NEXT: signal s : unknown 1, unresolved at
-- CHECK: unit 5: work.top(a)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: the actual of port j of instance u1: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch1 is not declared
-- CHECK-NEXT: unknown 1: the actual of port j of instance u2: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch2 is not declared
-- CHECK-NEXT: unknown 2: the actual of port j of instance u3: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch3 is not declared
-- CHECK-NEXT: unknown 3: the actual of port j of instance u4: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch4 is not declared
-- CHECK-NEXT: unknown 4: the value of generic n: error, DT0351 at t.vhd:{{[0-9.]+}}: generic n has no actual and no default (LRM 6.5.6.2)
-- CHECK-NEXT: unknown 5: the actual of port j of instance u5: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch5 is not declared
-- CHECK-NEXT: unknown 6: the actual of port j of instance u6: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch6 is not declared
-- CHECK-NEXT: signal b : type 0, unresolved at
-- CHECK-NEXT: instance u1 in block 0: unit 0 at
-- CHECK-NEXT: port 0 => b
-- CHECK-NEXT: port 1 => unknown 0
-- CHECK-NEXT: instance u2 in block 0: unit 1 at
-- CHECK-NEXT: port 0 => b
-- CHECK-NEXT: port 1 => unknown 1
-- CHECK-NEXT: instance u3 in block 0: unit 2 at
-- CHECK-NEXT: port 0 => b
-- CHECK-NEXT: port 1 => unknown 2
-- CHECK-NEXT: instance u4 in block 0: unit 3 at
-- CHECK-NEXT: port 0 => b
-- CHECK-NEXT: port 1 => unknown 3
-- CHECK-NEXT: instance u5 in block 0: black box work.top(a).box at
-- CHECK-NEXT: generic n : type 1 = unknown 4
-- CHECK-NEXT: port i : in type 0
-- CHECK-NEXT: port j : in type 0 = '0'
-- CHECK-NEXT: port 0 => b
-- CHECK-NEXT: port 1 => unknown 5
-- CHECK-NEXT: instance u6 in block 0: unit 4 at
-- CHECK-NEXT: port 0 => b
-- CHECK-NEXT: port 1 => unknown 6
-- FILE: t.vhd
entity leaf is
  generic (n : integer);
  port (i : in bit; j : in bit := '0');
end entity;
architecture a of leaf is
  signal s : bit_vector(n downto 0);
begin
end architecture;
entity top is
end entity;
architecture a of top is
  component box is
    generic (n : integer);
    port (i : in bit; j : in bit := '0');
  end component;
  signal b : bit;
begin
  u1 : entity work.leaf port map (i => b, j => nosuch1);
  u2 : entity work.leaf generic map (m => 2) port map (i => b, j => nosuch2);
  u3 : entity work.leaf generic map (n = 2) port map (i => b, j => nosuch3);
  u4 : entity work.leaf generic map (n => 2 port map (i => b, j => nosuch4);
  u5 : box port map (i => b, j => nosuch5);
  u6 : entity work.leaf generic map (n => 2, n => 3) port map (i => b, j => nosuch6);
end architecture;
