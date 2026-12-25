-- An error in the same map or statement is no reason for a legal value that
-- is not evaluated: the generic of an instance, a black box and a block, one
-- given by a binding and the actual of a port keep the warning that says so,
-- beside unknowns that cite the error (DS-12).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: unknown 0: the value of generic n: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of generic n is not evaluated (attribute) (in work.leaf(a))
-- CHECK-NEXT: generic n : type 0 = unknown 0 at
-- CHECK-NEXT: port i : in type 1, unresolved at
-- CHECK-NEXT: port j : in type 1, unresolved at
-- CHECK-NEXT: port k : in type 0, unresolved = 0 at
-- CHECK: unit 1: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: generic n : type 0 = 1 at
-- CHECK-NEXT: port i : in type 1, unresolved at
-- CHECK-NEXT: port j : in type 1, unresolved at
-- CHECK-NEXT: port k : in type 0, unresolved = 0 at
-- CHECK: unit 2: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: unknown 0: the value of generic n: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of generic n is not evaluated (attribute) (in work.leaf(a))
-- CHECK-NEXT: generic n : type 0 = unknown 0 at
-- CHECK-NEXT: port i : in type 1, unresolved at
-- CHECK-NEXT: port j : in type 1, unresolved at
-- CHECK-NEXT: port k : in type 0, unresolved = 0 at
-- CHECK: unit 3: work.top(a)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: the actual of port j of instance u1: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch1 is not declared
-- CHECK-NEXT: unknown 1: the actual of port i of instance u2: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch2 is not declared
-- CHECK-NEXT: unknown 2: the actual of port k of instance u2: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the actual of port k of instance u2 is not evaluated (attribute) (in work.top(a))
-- CHECK-NEXT: unknown 3: the value of generic n: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of generic n is not evaluated (attribute) (in work.top(a))
-- CHECK-NEXT: unknown 4: the actual of port j of instance u3: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch3 is not declared
-- CHECK-NEXT: unknown 5: the actual of port j of instance u4: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch4 is not declared
-- CHECK-NEXT: unknown 6: the actual of port i of block u5: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch5 is not declared
-- CHECK-NEXT: unknown 7: the value of generic n: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of generic n is not evaluated (attribute) (in work.top(a))
-- CHECK-NEXT: signal b : type 0, unresolved at
-- CHECK-NEXT: block 1 u5 in 0: block at
-- CHECK-NEXT: generic n : type 1 = unknown 7 at
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port 0 => unknown 6
-- CHECK-NEXT: instance u1 in block 0: unit 0 at
-- CHECK-NEXT: port 0 => b
-- CHECK-NEXT: port 1 => unknown 0
-- CHECK-NEXT: port 2 => open
-- CHECK-NEXT: instance u2 in block 0: unit 1 at
-- CHECK-NEXT: port 0 => unknown 1
-- CHECK-NEXT: port 1 => b
-- CHECK-NEXT: port 2 => unknown 2
-- CHECK-NEXT: instance u3 in block 0: black box work.top(a).box at
-- CHECK-NEXT: generic n : type 1 = unknown 3
-- CHECK-NEXT: port i : in type 0
-- CHECK-NEXT: port j : in type 0
-- CHECK-NEXT: port k : in type 1 = 0
-- CHECK-NEXT: port 0 => b
-- CHECK-NEXT: port 1 => unknown 4
-- CHECK-NEXT: port 2 => open
-- CHECK-NEXT: instance u4 in block 0: unit 2 [component work.top(a).bound] at
-- CHECK-NEXT: port 0 => b
-- CHECK-NEXT: port 1 => unknown 5
-- CHECK-NEXT: port 2 => open
-- FILE: t.vhd
package pack is
  constant c : bit_vector(7 downto 0) := x"5a";
  attribute level : integer;
  attribute level of c : constant is 7;
end package;
use work.pack.all;
entity leaf is
  generic (n : integer := 1);
  port (i, j : in bit; k : in integer := 0);
end entity;
architecture a of leaf is
begin
end architecture;
use work.pack.all;
entity top is
end entity;
architecture a of top is
  component box is
    generic (n : integer := 1);
    port (i, j : in bit; k : in integer := 0);
  end component;
  component bound is
    port (i, j : in bit);
  end component;
  for u4 : bound use entity work.leaf
    generic map (n => c'level) port map (i => i, j => nosuch4);
  signal b : bit;
begin
  u1 : entity work.leaf generic map (n => c'level) port map (i => b, j => nosuch1);
  u2 : entity work.leaf port map (i => nosuch2, j => b, k => c'level);
  u3 : box generic map (n => c'level) port map (i => b, j => nosuch3);
  u4 : bound port map (i => b, j => b);
  u5 : block
    generic (n : integer := 1);
    generic map (n => c'level);
    port (i : in bit);
    port map (i => nosuch5);
  begin
  end block;
end architecture;
