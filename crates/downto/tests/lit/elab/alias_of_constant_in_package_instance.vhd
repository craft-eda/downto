-- An alias of a constant or a generic constant of a generic package denotes
-- that of the instance, also in a package declared in it, with a subtype of
-- its own, or through another alias (LRM 4.9, 6.6.2).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic m : natural = 3
-- CHECK-NEXT:   s1: work.sub(a)
-- CHECK-NEXT:     generic q : ?
-- CHECK-NEXT:     constant r1 : natural = 2
-- CHECK-NEXT:     constant r2 : natural = 20
-- CHECK-NEXT:     constant r4 : bit_vector(1 to 2) = "01" (1 to 2)
-- CHECK-NEXT:     constant r5 : natural = 22
-- CHECK-NEXT:   s2: work.sub(a)
-- CHECK-NEXT:     generic q : ?
-- CHECK-NEXT:     constant r1 : natural = 3
-- CHECK-NEXT:     constant r2 : natural = 30
-- CHECK-NEXT:     constant r4 : bit_vector(1 to 2) = "01" (1 to 2)
-- CHECK-NEXT:     constant r5 : natural = 33
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  generic (n : natural);
  constant k : natural := n * 10;
  constant v : bit_vector(n downto 0) := (0 => '1', others => '0');
  alias an is n;
  alias ak : natural is k;
  alias aa is ak;
  alias as : bit_vector(1 to 2) is v(1 downto 0);
  package c is
    alias ac is k;
    constant w : natural := ac + an;
  end package;
end package;
package j is new work.p generic map (n => 2);
entity sub is generic (package q is new work.p generic map (<>)); end entity;
architecture a of sub is
  constant r1 : natural := q.an;
  constant r2 : natural := q.aa;
  constant r4 : bit_vector(1 to 2) := q.as;
  constant r5 : natural := q.c.w;
begin end architecture;
entity top is generic (m : natural := 3); end entity;
architecture a of top is
  package l is new work.p generic map (n => m);
begin
  s1 : entity work.sub generic map (q => work.j);
  s2 : entity work.sub generic map (q => l);
end architecture;
