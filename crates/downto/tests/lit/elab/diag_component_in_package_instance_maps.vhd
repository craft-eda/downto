-- The maps of an instance of a component seen through a package instance are
-- checked with the types the package instance gives its formals (LRM 4.9,
-- 6.5.7.2, 6.5.7.3): el is character in q, so 5 is no actual of c and i none
-- of z; the actual of v has 2 elements, not 3; and a formal without an
-- actual or default is reported. The default binding compares the same
-- types (7.3.3): x is of the type rec of work.gi in one, and of q in the
-- other.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   signal r : rec
-- CHECK-NEXT:   signal r2 : rec
-- CHECK-NEXT:   signal c : character
-- CHECK-NEXT:   signal i : integer
-- CHECK-NEXT:   signal b : bit
-- CHECK-NEXT:   signal v : bit_vector(3 downto 1)
-- CHECK-NEXT:   ok: unbound [component cg]
-- CHECK-NEXT:   bad1: unbound [component cg]
-- CHECK-NEXT:   bad2: unbound [component cg]
-- CHECK-NEXT:   bad3: unbound [component cg]
-- CHECK-NEXT:   ok4: work.leaf(a) [component leaf]
-- CHECK-NEXT:     port x : in rec
-- CHECK-NEXT:   bad4: not elaborated
-- CHECK-NEXT: t.vhd:322..325: error[DT0443]: local port x of component leaf is of type rec, and port x of entity work.leaf of type rec, so the default map aspect cannot associate them (LRM 7.3.3) (in instance :top:bad4)
-- CHECK-NEXT: t.vhd:930..931: error[DT0302]: expression of type universal_integer where type character is required
-- CHECK-NEXT: t.vhd:948..949: error[DT0302]: expression of type bit where type integer is required
-- CHECK-NEXT: t.vhd:964..965: error[DT0302]: expression of type integer where type character is required
-- CHECK-NEXT: t.vhd:1069..1073: error[DT0401]: value of length 2 does not match the length 3 of bit_vector (in instance :top:bad2)
-- CHECK-NEXT: t.vhd:1085..1089: error[DT0351]: generic c has no actual and no default (LRM 6.5.6.2)
-- CHECK-NEXT: t.vhd:1085..1089: error[DT0351]: generic t has no actual and no default (LRM 6.5.6.2)
-- CHECK-NEXT: t.vhd:1100..1101: error[DT0367]: port v of mode in has no actual, and it has no default (LRM 6.5.6.3)
-- CHECK-NEXT: t.vhd:1100..1101: error[DT0367]: port x of mode in has no actual, and it has no default (LRM 6.5.6.3)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : natural; type el);
  type rec is record
    a : bit_vector(w downto 0);
    b : el;
  end record;
  component cg is
    generic (type t; n : natural := w; c : el);
    port (x : in t; y : in rec; z : out el; v : in bit_vector(n downto 1));
  end component;
  component leaf is
    port (x : in rec);
  end component;
end package;
package gi is new work.g generic map (w => 2, el => bit);
entity leaf is
  port (x : in work.gi.rec);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture a of top is
  package q is new work.g generic map (w => 3, el => character);
  signal r : q.rec;
  signal r2 : work.gi.rec;
  signal c : character;
  signal i : integer;
  signal b : bit;
  signal v : bit_vector(3 downto 1);
begin
  ok : q.cg generic map (t => integer, c => 'x') port map (x => i, y => r, z => c, v => v);
  bad1 : q.cg generic map (t => integer, c => 5) port map (x => b, y => r, z => i, v => v);
  bad2 : q.cg generic map (t => integer, c => 'x') port map (x => i, y => r, z => open, v => "00");
  bad3 : q.cg port map (y => r);
  ok4 : work.gi.leaf port map (x => r2);
  bad4 : q.leaf port map (x => r);
end architecture;
