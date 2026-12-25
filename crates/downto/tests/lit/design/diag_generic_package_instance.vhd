-- What a generic package declares is unknown because of the error in the
-- actual instance, in a design entity (unit 0) and in a block, and known
-- where the instance has none (unit 1) (DS-4, DS-12, LRM 6.5.5).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.e(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: the subtype of port p: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch is not declared
-- CHECK-NEXT: unknown 1: the value of constant k: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch is not declared
-- CHECK-NEXT: generic z : package is work.top(a).wrong at
-- CHECK-NEXT: port p : in unknown 0, unresolved at
-- CHECK-NEXT: constant k : type 0 = unknown 1 at
-- CHECK: unit 1: work.e(a)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 3: r = work.e.z.r record (a : type 2)
-- CHECK-NEXT: type 4: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: generic z : package is work.top(a).right at
-- CHECK-NEXT: port p : in type 3, unresolved at
-- CHECK-NEXT: constant k : type 4 = 3 at
-- CHECK: unit 2: work.top(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 3 downto 0) of type 2
-- CHECK-NEXT: type 4: r = work.top(a).right.r record (a : type 3)
-- CHECK-NEXT: unknown 0: the value of generic n: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch is not declared
-- CHECK-NEXT: unknown 1: the value of constant k: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch is not declared
-- CHECK-NEXT: unknown 2: the subtype of signal x: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch is not declared
-- CHECK-NEXT: unknown 3: the actual of port p of instance u1: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch is not declared
-- CHECK-NEXT: unknown 4: the actual of port q of block b: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch is not declared
-- CHECK-NEXT: unknown 5: the subtype of port q: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch is not declared
-- CHECK-NEXT: unknown 6: the value of constant k: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch is not declared
-- CHECK-NEXT: constant n of work.top(a).wrong : type 0 = unknown 0 at
-- CHECK-NEXT: constant k of work.top(a).wrong : type 0 = unknown 1 at
-- CHECK-NEXT: constant n of work.top(a).right : type 0 = 3 at
-- CHECK-NEXT: constant k of work.top(a).right : type 0 = 3 at
-- CHECK-NEXT: signal x : unknown 2, unresolved at
-- CHECK-NEXT: signal y : type 4, unresolved at
-- CHECK-NEXT: block 1 b in 0: block at
-- CHECK-NEXT: generic z : package is work.top(a).wrong at
-- CHECK-NEXT: port q : in unknown 5, unresolved at
-- CHECK-NEXT: port 0 => unknown 4
-- CHECK-NEXT: constant k : type 0 = unknown 6 at
-- CHECK-NEXT: instance u1 in block 0: unit 0 at
-- CHECK-NEXT: port 0 => unknown 3
-- CHECK-NEXT: instance u2 in block 0: unit 1 at
-- CHECK-NEXT: port 0 => y
-- FILE: t.vhd
package u is
  generic (n : integer);
  constant k : integer := n;
  type r is record
    a : bit_vector(n downto 0);
  end record;
end package;

entity e is
  generic (package z is new work.u generic map (<>));
  port (p : in z.r);
end entity;

architecture a of e is
  constant k : integer := z.k;
begin
end architecture;

entity top is
end entity;

architecture a of top is
  package wrong is new work.u generic map (n => nosuch);
  package right is new work.u generic map (n => 3);
  signal x : wrong.r;
  signal y : right.r;
begin
  u1 : entity work.e generic map (z => wrong) port map (p => x);
  u2 : entity work.e generic map (z => right) port map (p => y);
  b : block
    generic (package z is new work.u generic map (<>));
    generic map (z => wrong);
    port (q : in z.r);
    port map (q => x);
    constant k : integer := z.k;
  begin
  end block;
end architecture;
