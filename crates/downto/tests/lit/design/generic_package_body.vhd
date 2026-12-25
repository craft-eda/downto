-- What the body of a generic package declares belongs to each instance of it,
-- with the full declaration of a deferred constant (DS-5, LRM 4.8, 4.9).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.top(a)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 0 range 8 downto 0) of type 1
-- CHECK-NEXT: constant n of work.top(a).p : type 0 = 3 at
-- CHECK-NEXT: constant spec of work.top(a).p : type 0 = 8 at
-- CHECK-NEXT: constant inner of work.top(a).p(body) : type 0 = 4 at
-- CHECK-NEXT: signal hidden of work.top(a).p(body) : type 2, unresolved at
-- CHECK-NEXT: signal s : type 3, unresolved at
-- FILE: t.vhd
package gp is
  generic (n : natural);
  constant spec : natural;
end package;
package body gp is
  constant inner : natural := n + 1;
  constant spec : natural := inner * 2;
  signal hidden : bit_vector(n downto 0);
end package body;
entity top is
end entity;
architecture a of top is
  package p is new work.gp generic map (n => 3);
  signal s : bit_vector(p.spec downto 0);
begin
end architecture;
