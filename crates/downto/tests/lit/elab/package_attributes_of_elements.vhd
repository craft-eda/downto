-- The bounds of an element of an object of another package are those of its
-- value or subtype (LRM 6.4.2.3, 16.2), in the package itself, in a function
-- of it and in a design entity.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic g : natural = 3
-- CHECK-NEXT:   constant c : natural = 4
-- CHECK-NEXT:   signal s : bit_vector(1 to 4)
-- CHECK-NEXT:   constant cn : natural = 4
-- CHECK-NEXT:   constant cf : natural = 453
-- CHECK-NEXT:   signal sg : gr
-- CHECK-NEXT:   constant cg : natural = 3
-- CHECK-NEXT:   signal st : bit_vector(1 to 3)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type rec is record a : bit_vector(1 to 4); end record;
  type vec is array (natural range <>) of bit_vector(3 downto 0);
  type rn is record a : bit_vector; v : vec(0 to 1); end record;
  constant z : rec := (a => "0101");
  constant zn : rn := (a => "0101", v => ("0000", "1111"));
  constant c1 : natural := z.a'length;
  constant c2 : natural := zn.a'length;
  constant c3 : natural := zn.v(1)'left;
  constant c4 : natural := zn.a(1 to 2)'right;
  function f (x : rn) return natural;
end package;
package body p is
  function f (x : rn) return natural is
    variable y : rn(a(5 downto 1));
  begin
    return x.a'length * 100 + y.a'left * 10 + y.v(0)'left;
  end function;
end package body;
entity top is generic (g : natural := 3); end entity;
architecture a of top is
  constant c : natural := work.p.z.a'length;
  signal s : bit_vector(work.p.z.a'range);
  constant cn : natural := work.p.zn.a'length;
  constant cf : natural := work.p.f(work.p.zn);
  type gr is record a : bit_vector(1 to g); end record;
  signal sg : gr;
  constant cg : natural := sg.a'length;
  signal st : bit_vector(sg.a'range);
begin end architecture;
