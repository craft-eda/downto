-- The interface of a component is elaborated with each instance and can read
-- a generic of the design entity around it, so instances that leave a generic
-- or port to a default or subtype there that is not evaluated share no unit
-- (u and w in m1 and m2). The default of the design entity itself is the same
-- for all, which share (v) (DS-2, LRM 6.8, 14.5.4).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: the value of generic n: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of generic n is not evaluated (attribute) (in work.leaf(a))
-- CHECK-NEXT: generic n : type 0 = unknown 0 at
-- CHECK: unit 1: work.wide(a)
-- CHECK: unknown 0: the subtype of port p: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of port p is not evaluated (attribute) (in work.wide(a))
-- CHECK-NEXT: port p : in unknown 0, unresolved at
-- CHECK: unit 2: work.valued(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: the value of generic m: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of generic m is not evaluated (attribute) (in work.valued(a))
-- CHECK-NEXT: generic n : type 0 = 1 at
-- CHECK-NEXT: generic m : type 0 = unknown 0 at
-- CHECK: unit 3: work.mid(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: the subtype of signal s: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of signal s is not evaluated (attribute) (in work.mid(a))
-- CHECK-NEXT: unknown 1: the actual of port p of instance w: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the actual of port p of instance w is not evaluated (attribute) (in work.mid(a))
-- CHECK-NEXT: generic k : type 0 = 1 at
-- CHECK-NEXT: signal s : unknown 0, unresolved at
-- CHECK-NEXT: instance u in block 0: unit 0 [component work.mid(a).leaf] at
-- CHECK-NEXT: instance w in block 0: unit 1 [component work.mid(a).wide] at
-- CHECK-NEXT: port 0 => unknown 1
-- CHECK-NEXT: instance v in block 0: unit 2 at
-- CHECK: unit 4: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: the value of generic n: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of generic n is not evaluated (attribute) (in work.leaf(a))
-- CHECK-NEXT: generic n : type 0 = unknown 0 at
-- CHECK: unit 5: work.wide(a)
-- CHECK: unknown 0: the subtype of port p: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of port p is not evaluated (attribute) (in work.wide(a))
-- CHECK-NEXT: port p : in unknown 0, unresolved at
-- CHECK: unit 6: work.mid(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: the subtype of signal s: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of signal s is not evaluated (attribute) (in work.mid(a))
-- CHECK-NEXT: unknown 1: the actual of port p of instance w: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the actual of port p of instance w is not evaluated (attribute) (in work.mid(a))
-- CHECK-NEXT: generic k : type 0 = 2 at
-- CHECK-NEXT: signal s : unknown 0, unresolved at
-- CHECK-NEXT: instance u in block 0: unit 4 [component work.mid(a).leaf] at
-- CHECK-NEXT: instance w in block 0: unit 5 [component work.mid(a).wide] at
-- CHECK-NEXT: port 0 => unknown 1
-- CHECK-NEXT: instance v in block 0: unit 2 at
-- CHECK: unit 7: work.top(a)
-- CHECK: instance m1 in block 0: unit 3 at
-- CHECK-NEXT: instance m2 in block 0: unit 6 at
-- FILE: t.vhd
package pack is
  constant c : bit := '0';
  attribute level : integer;
  attribute level of c : constant is 7;
end package;
entity leaf is
  generic (n : integer := 1);
end entity;
architecture a of leaf is
begin
end architecture;
entity wide is
  port (p : in bit_vector);
end entity;
architecture a of wide is
begin
end architecture;
use work.pack.all;
entity valued is
  generic (n : integer := 1; m : integer := c'level);
end entity;
architecture a of valued is
begin
end architecture;
use work.pack.all;
entity mid is
  generic (k : integer);
end entity;
architecture a of mid is
  component leaf is
    generic (n : integer := c'level + k);
  end component;
  component wide is
    port (p : in bit_vector(c'level + k downto 0));
  end component;
  signal s : bit_vector(c'level + k downto 0);
begin
  u : leaf;
  w : wide port map (p => s);
  v : entity work.valued;
end architecture;
entity top is
end entity;
architecture a of top is
begin
  m1 : entity work.mid generic map (k => 1);
  m2 : entity work.mid generic map (k => 2);
end architecture;
