-- Instances that leave a generic or port unknown share no unit, even where
-- all else agrees: each cites its own error, two levels down (u in m1 and m2)
-- and in each block of a generate statement (g) as well. Those that give
-- every generic a value still share one (m3, m4) (DS-2, DS-12).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 3 downto 0) of type 2
-- CHECK-NEXT: type 4: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 5: std.standard.bit_vector array (type 1 range 7 downto 0) of type 2
-- CHECK-NEXT: unknown 0: the default value of port e: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the default value of port e is not evaluated (failed) (in work.leaf(a))
-- CHECK-NEXT: unknown 1: the value of constant h: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant h is not evaluated (attribute) (in work.leaf(a))
-- CHECK-NEXT: generic n : type 0 = 3 at
-- CHECK-NEXT: generic m : type 0 = 1 at
-- CHECK-NEXT: port d : in type 3, unresolved at
-- CHECK-NEXT: port e : in type 1, unresolved = unknown 0 at
-- CHECK-NEXT: constant c : type 0 = 4 at
-- CHECK-NEXT: constant k : type 4 = 1 at
-- CHECK-NEXT: constant bits : type 5 = "01011010" (7 downto 0) at
-- CHECK-NEXT: constant h : type 0 = unknown 1 at
-- CHECK: unit 1: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 3: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 1 range 7 downto 0) of type 3
-- CHECK-NEXT: unknown 0: the value of generic n: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch1 is not declared
-- CHECK-NEXT: unknown 1: the subtype of port d: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch1 is not declared
-- CHECK-NEXT: unknown 2: the default value of port e: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch1 is not declared
-- CHECK-NEXT: unknown 3: the value of constant c: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch1 is not declared
-- CHECK-NEXT: unknown 4: the value of constant h: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant h is not evaluated (attribute) (in work.leaf(a))
-- CHECK-NEXT: generic n : type 0 = unknown 0 at
-- CHECK-NEXT: generic m : type 0 = 1 at
-- CHECK-NEXT: port d : in unknown 1, unresolved at
-- CHECK-NEXT: port e : in type 1, unresolved = unknown 2 at
-- CHECK-NEXT: constant c : type 0 = unknown 3 at
-- CHECK-NEXT: constant k : type 2 = 1 at
-- CHECK-NEXT: constant bits : type 4 = "01011010" (7 downto 0) at
-- CHECK-NEXT: constant h : type 0 = unknown 4 at
-- CHECK: unit 2: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 3: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 1 range 7 downto 0) of type 3
-- CHECK-NEXT: unknown 0: the value of generic n: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch2 is not declared
-- CHECK-NEXT: unknown 1: the subtype of port d: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch2 is not declared
-- CHECK-NEXT: unknown 2: the default value of port e: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch2 is not declared
-- CHECK-NEXT: unknown 3: the value of constant c: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch2 is not declared
-- CHECK-NEXT: unknown 4: the value of constant h: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant h is not evaluated (attribute) (in work.leaf(a))
-- CHECK-NEXT: generic n : type 0 = unknown 0 at
-- CHECK-NEXT: generic m : type 0 = 1 at
-- CHECK-NEXT: port d : in unknown 1, unresolved at
-- CHECK-NEXT: port e : in type 1, unresolved = unknown 2 at
-- CHECK-NEXT: constant c : type 0 = unknown 3 at
-- CHECK-NEXT: constant k : type 2 = 1 at
-- CHECK-NEXT: constant bits : type 4 = "01011010" (7 downto 0) at
-- CHECK-NEXT: constant h : type 0 = unknown 4 at
-- CHECK: unit 3: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 3 downto 0) of type 2
-- CHECK-NEXT: type 4: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 5: std.standard.bit_vector array (type 1 range 7 downto 0) of type 2
-- CHECK-NEXT: unknown 0: the default value of port e: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the default value of port e is not evaluated (failed) (in work.leaf(a))
-- CHECK-NEXT: unknown 1: the value of constant k: error, DT0400 at t.vhd:{{[0-9.]+}}: value -3 is outside the range 1 to 2147483647 of positive (in instance :top:u3)
-- CHECK-NEXT: unknown 2: the value of constant h: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant h is not evaluated (attribute) (in work.leaf(a))
-- CHECK-NEXT: generic n : type 0 = 3 at
-- CHECK-NEXT: generic m : type 0 = -3 at
-- CHECK-NEXT: port d : in type 3, unresolved at
-- CHECK-NEXT: port e : in type 1, unresolved = unknown 0 at
-- CHECK-NEXT: constant c : type 0 = 4 at
-- CHECK-NEXT: constant k : type 4 = unknown 1 at
-- CHECK-NEXT: constant bits : type 5 = "01011010" (7 downto 0) at
-- CHECK-NEXT: constant h : type 0 = unknown 2 at
-- CHECK: unit 4: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 3 downto 0) of type 2
-- CHECK-NEXT: type 4: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 5: std.standard.bit_vector array (type 1 range 7 downto 0) of type 2
-- CHECK-NEXT: unknown 0: the default value of port e: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the default value of port e is not evaluated (failed) (in work.leaf(a))
-- CHECK-NEXT: unknown 1: the value of constant k: error, DT0400 at t.vhd:{{[0-9.]+}}: value -4 is outside the range 1 to 2147483647 of positive (in instance :top:u4)
-- CHECK-NEXT: unknown 2: the value of constant h: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant h is not evaluated (attribute) (in work.leaf(a))
-- CHECK-NEXT: generic n : type 0 = 3 at
-- CHECK-NEXT: generic m : type 0 = -4 at
-- CHECK-NEXT: port d : in type 3, unresolved at
-- CHECK-NEXT: port e : in type 1, unresolved = unknown 0 at
-- CHECK-NEXT: constant c : type 0 = 4 at
-- CHECK-NEXT: constant k : type 4 = unknown 1 at
-- CHECK-NEXT: constant bits : type 5 = "01011010" (7 downto 0) at
-- CHECK-NEXT: constant h : type 0 = unknown 2 at
-- CHECK: unit 5: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 3: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 1 range 7 downto 0) of type 3
-- CHECK-NEXT: unknown 0: the value of generic n: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch3 is not declared
-- CHECK-NEXT: unknown 1: the subtype of port d: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch3 is not declared
-- CHECK-NEXT: unknown 2: the default value of port e: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch3 is not declared
-- CHECK-NEXT: unknown 3: the value of constant c: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch3 is not declared
-- CHECK-NEXT: unknown 4: the value of constant h: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant h is not evaluated (attribute) (in work.leaf(a))
-- CHECK-NEXT: generic n : type 0 = unknown 0 at
-- CHECK-NEXT: generic m : type 0 = 1 at
-- CHECK-NEXT: port d : in unknown 1, unresolved at
-- CHECK-NEXT: port e : in type 1, unresolved = unknown 2 at
-- CHECK-NEXT: constant c : type 0 = unknown 3 at
-- CHECK-NEXT: constant k : type 2 = 1 at
-- CHECK-NEXT: constant bits : type 4 = "01011010" (7 downto 0) at
-- CHECK-NEXT: constant h : type 0 = unknown 4 at
-- CHECK: unit 6: work.mid(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 3 downto 0) of type 2
-- CHECK-NEXT: type 4: std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: unknown 0: the value of generic n: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch3 is not declared
-- CHECK-NEXT: generic n : type 0 = unknown 0 at
-- CHECK-NEXT: signal s : type 3, unresolved at
-- CHECK-NEXT: instance u in block 0: unit 5 at
-- CHECK-NEXT: port 0 => s
-- CHECK-NEXT: port 1 => 1
-- CHECK: unit 7: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 3: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 1 range 7 downto 0) of type 3
-- CHECK-NEXT: unknown 0: the value of generic n: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch4 is not declared
-- CHECK-NEXT: unknown 1: the subtype of port d: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch4 is not declared
-- CHECK-NEXT: unknown 2: the default value of port e: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch4 is not declared
-- CHECK-NEXT: unknown 3: the value of constant c: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch4 is not declared
-- CHECK-NEXT: unknown 4: the value of constant h: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant h is not evaluated (attribute) (in work.leaf(a))
-- CHECK-NEXT: generic n : type 0 = unknown 0 at
-- CHECK-NEXT: generic m : type 0 = 1 at
-- CHECK-NEXT: port d : in unknown 1, unresolved at
-- CHECK-NEXT: port e : in type 1, unresolved = unknown 2 at
-- CHECK-NEXT: constant c : type 0 = unknown 3 at
-- CHECK-NEXT: constant k : type 2 = 1 at
-- CHECK-NEXT: constant bits : type 4 = "01011010" (7 downto 0) at
-- CHECK-NEXT: constant h : type 0 = unknown 4 at
-- CHECK: unit 8: work.mid(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 3 downto 0) of type 2
-- CHECK-NEXT: type 4: std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: unknown 0: the value of generic n: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch4 is not declared
-- CHECK-NEXT: generic n : type 0 = unknown 0 at
-- CHECK-NEXT: signal s : type 3, unresolved at
-- CHECK-NEXT: instance u in block 0: unit 7 at
-- CHECK-NEXT: port 0 => s
-- CHECK-NEXT: port 1 => 1
-- CHECK: unit 9: work.mid(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 3 downto 0) of type 2
-- CHECK-NEXT: type 4: std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: generic n : type 0 = 3 at
-- CHECK-NEXT: signal s : type 3, unresolved at
-- CHECK-NEXT: instance u in block 0: unit 0 at
-- CHECK-NEXT: port 0 => s
-- CHECK-NEXT: port 1 => 1
-- CHECK: unit 10: work.top(a)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 3: std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 4: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: what instance u is bound to: error, DT0400 at t.vhd:{{[0-9.]+}}: value -7 is outside the range 0 to 2147483647 of natural (in instance :top:g(0):u)
-- CHECK-NEXT: unknown 1: what instance u is bound to: error, DT0400 at t.vhd:{{[0-9.]+}}: value -6 is outside the range 0 to 2147483647 of natural (in instance :top:g(1):u)
-- CHECK-NEXT: signal s : type 2, unresolved at
-- CHECK-NEXT: block 1 g in 0: for generate, i : type 4 = 0 at
-- CHECK-NEXT: block 2 g in 0: for generate, i : type 4 = 1 at
-- CHECK-NEXT: instance u0 in block 0: unit 0 at
-- CHECK-NEXT: port 0 => s
-- CHECK-NEXT: port 1 => 1
-- CHECK-NEXT: instance u1 in block 0: unit 1 at
-- CHECK-NEXT: port 0 => s
-- CHECK-NEXT: port 1 => 1
-- CHECK-NEXT: instance u2 in block 0: unit 2 at
-- CHECK-NEXT: port 0 => s
-- CHECK-NEXT: port 1 => 1
-- CHECK-NEXT: instance u3 in block 0: unit 3 at
-- CHECK-NEXT: port 0 => s
-- CHECK-NEXT: port 1 => 1
-- CHECK-NEXT: instance u4 in block 0: unit 4 at
-- CHECK-NEXT: port 0 => s
-- CHECK-NEXT: port 1 => 1
-- CHECK-NEXT: instance m1 in block 0: unit 6 at
-- CHECK-NEXT: instance m2 in block 0: unit 8 at
-- CHECK-NEXT: instance m3 in block 0: unit 9 at
-- CHECK-NEXT: instance m4 in block 0: unit 9 at
-- CHECK-NEXT: instance u in block 1: unknown 0 at
-- CHECK-NEXT: instance u in block 2: unknown 1 at
-- FILE: t.vhd
entity leaf is
  generic (n : integer := 1; m : integer := 1);
  port (d : in bit_vector(n downto 0); e : in natural := n - 5);
end entity;
architecture a of leaf is
  constant c : integer := n + 1;
  constant k : positive := m;
  constant bits : bit_vector(7 downto 0) := x"5a";
  attribute level : integer;
  attribute level of bits : constant is 7;
  constant h : integer := bits'level + n;
begin
end architecture;
entity mid is
  generic (n : integer);
end entity;
architecture a of mid is
  signal s : bit_vector(3 downto 0);
begin
  u : entity work.leaf generic map (n => n) port map (d => s, e => 1);
end architecture;
entity top is
end entity;
architecture a of top is
  signal s : bit_vector(3 downto 0);
begin
  u0 : entity work.leaf generic map (n => 3) port map (d => s, e => 1);
  u1 : entity work.leaf generic map (n => nosuch1) port map (d => s, e => 1);
  u2 : entity work.leaf generic map (n => nosuch2) port map (d => s, e => 1);
  u3 : entity work.leaf generic map (n => 3, m => -3) port map (d => s, e => 1);
  u4 : entity work.leaf generic map (n => 3, m => -4) port map (d => s, e => 1);
  m1 : entity work.mid generic map (n => nosuch3);
  m2 : entity work.mid generic map (n => nosuch4);
  m3 : entity work.mid generic map (n => 3);
  m4 : entity work.mid generic map (n => 3);
  g : for i in 0 to 1 generate
    u : entity work.leaf generic map (n => natural'(i - 7)) port map (d => s, e => 1);
  end generate;
end architecture;
