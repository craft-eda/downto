-- The same places with static expressions, and primaries the text makes
-- locally static or globally static: 'SIMPLE_NAME of a constant (LRM
-- 9.4.2 f), a generic of a package that maps its own generics, which is
-- not classified (LRM 9.4.2 c), a call of a pure method (LRM 9.4.3 i), and
-- an attribute of a port of a fully constrained subtype (LRM 9.4.2 f).
-- NVC 1.23.1 rejects the method call in the generate condition and
-- 'SIMPLE_NAME as a choice; GHDL 6.1.0 rejects the choices that name the
-- package with the generic map.
-- An alias whose subtype indication leaves its index range open is seen
-- with the range of the object it aliases (LRM 6.6.2), so acs is locally
-- static. The value of an attribute of a package that is no design unit
-- need not be locally static (LRM 7.2). NVC 1.23.1 rejects acs'length + 50;
-- GHDL 6.1.0 rejects it, then fails with an internal error.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
package pkm is
  generic (n : integer);
  generic map (n => 3);
  constant c : integer := n;
end;
package pt is
  type counter is protected
    function get return integer;
  end protected;
  constant base : integer := 1;
end;
package body pt is
  type counter is protected body
    function get return integer is
    begin
      return 1;
    end;
  end protected body;
end;
use work.pt.all;
entity e is
  generic (g : integer := base + 1; w : integer := 4);
  port (pv : in bit_vector(0 to 3) := (others => '0'));
  attribute a : integer;
  attribute a of e : entity is 3 + 4;
end;
architecture a of e is
  shared variable sv : counter;
  signal sb : bit;
  constant k : integer := 1;
  constant cb : bit_vector(0 to 1) := "01";
  alias acs : bit_vector is cb;
  package inner is
    constant z : integer := 0;
  end package;
  attribute b : integer;
  attribute b of inner : package is g;
  procedure q (x : integer := g; y : time := 1 ns) is
  begin
  end;
begin
  maybe : if sv.get = 1 generate
  end generate;
  gen : for i in 0 to 1 generate
    signal s : bit;
  begin
  end generate;
  process
    variable n : integer := 0;
    variable str : string(1 to 1) := "k";
    variable v : bit_vector(0 to 3);
    variable bv : bit_vector(0 to 1);
  begin
    case str is
      when k'simple_name => null;
      when others => null;
    end case;
    case n is
      when work.pkm.c + 10 => null;
      when work.pkm.n => null;
      when pv'length => null;
      when acs'length + 50 => null;
      when others => null;
    end case;
    case bv is
      when acs => null;
      when others => null;
    end case;
    n := v'length(1);
    wait until sb'delayed(w * 1 ns) = '1';
    sb <= <<signal .e.gen(1).s : bit>>;
    wait;
  end process;
end;
