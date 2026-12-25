-- What leads to an instance of a package within itself is unknown because of
-- the report that says so, not because of the error in another declaration of
-- that package. Two packages that instantiate one another have no such
-- report, and an error in the generic map of one is not the reason. A
-- declaration that reads a generic of a package instance cites the error in
-- the actual, and a default or subtype in the interface of a design entity
-- that reads an external name the one reported at the block with the instance
-- (DS-12, LRM 4.9, 8.7).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: the value of generic n: error, DT0461 at t.vhd:{{[0-9.]+}}: :top declares no object nosuch2 (LRM 8.7) (in instance :top)
-- CHECK-NEXT: unknown 1: the subtype of port p: error, DT0461 at t.vhd:{{[0-9.]+}}: :top declares no object nosuch3 (LRM 8.7) (in instance :top)
-- CHECK-NEXT: generic n : type 0 = unknown 0 at
-- CHECK-NEXT: port p : in unknown 1, unresolved = unknown 1 at
-- CHECK: unit 1: work.top(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: the value of generic n: error, DT0220 at t.vhd:{{[0-9.]+}}: function no_body has no body
-- CHECK-NEXT: unknown 1: the value of constant k: error, DT0220 at t.vhd:{{[0-9.]+}}: function no_body has no body
-- CHECK-NEXT: unknown 2: the value of constant of_a_call: error, DT0220 at t.vhd:{{[0-9.]+}}: function no_body has no body
-- CHECK-NEXT: unknown 3: the value of generic n: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch4 is not declared
-- CHECK-NEXT: unknown 4: the value of constant k: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch4 is not declared
-- CHECK-NEXT: unknown 5: the value of constant of_the_actual: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch4 is not declared
-- CHECK-NEXT: unknown 6: the value of constant of_no_end: error, DT0218 at t.vhd:{{[0-9.]+}}: package work.endless is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated package (LRM 4.9)
-- CHECK-NEXT: unknown 7: the value of constant own_of_two: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant own_of_two is not evaluated (endless-instance) (in work.top(a))
-- CHECK-NEXT: constant n of work.top(a).called : type 0 = unknown 0 at
-- CHECK-NEXT: constant k of work.top(a).called : type 0 = unknown 1 at
-- CHECK-NEXT: constant of_a_call : type 0 = unknown 2 at
-- CHECK-NEXT: constant n of work.top(a).given : type 0 = unknown 3 at
-- CHECK-NEXT: constant k of work.top(a).given : type 0 = unknown 4 at
-- CHECK-NEXT: constant of_the_actual : type 0 = unknown 5 at
-- CHECK-NEXT: constant of_no_end : type 0 = unknown 6 at
-- CHECK-NEXT: constant own_of_two : type 0 = unknown 7 at
-- CHECK-NEXT: block 1 b in 0: block at
-- CHECK-NEXT: instance u in block 1: unit 0 at
-- CHECK-NEXT: port 0 => open
-- FILE: t.vhd
package endless is
  generic (w : natural);
  constant wrong : integer := nosuch1;
  constant k : natural;
end package;
package body endless is
  package inner is new work.endless generic map (w => w + 1);
  constant k : natural := inner.k;
end package body;
package instance is new work.endless generic map (w => 1);
package ping is
  generic (w : natural; v : integer := 0);
  constant k : natural;
end package;
package body ping is
  package inner is new work.pong generic map (w => w + 1, v => nosuch5);
  constant k : natural := inner.k;
end package body;
package pong is
  generic (w : natural; v : integer := 0);
  constant k : natural;
end package;
package body pong is
  package inner is new work.ping generic map (w => w + 1);
  constant k : natural := inner.k;
end package body;
package first is new work.ping generic map (w => 1);
package counted is
  generic (n : integer);
  constant k : integer := n + 1;
end package;
entity leaf is
  generic (n : integer := << constant .top.nosuch2 : integer >>);
  port (p : in bit_vector(<< signal .top.nosuch3 : bit_vector >>'range) := (others => '0'));
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture a of top is
  function no_body return integer;
  package called is new work.counted generic map (n => no_body);
  constant of_a_call : integer := called.k;
  package given is new work.counted generic map (n => nosuch4'length);
  constant of_the_actual : integer := given.k;
  constant of_no_end : integer := work.instance.k;
  constant own_of_two : integer := work.first.k;
begin
  b : block
  begin
    u : entity work.leaf;
  end block;
end architecture;
