-- The name of an object alias must be a static name (LRM 6.6.2 c), and a
-- name is not one where it is a dereference, explicit (b14, bl, with or
-- without a subtype indication) or implicit through a selected, indexed or
-- slice name whose prefix is of an access type (re, ie, se), or where an
-- index expression or the discrete range of a slice is not static (vi,
-- vs; LRM 8.1). Each is reported at the name, and its uses report nothing
-- more. GHDL 6.1.0 and NVC 1.23.1 reject each one. alias_static_names.vhd
-- is the twin.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:426..432: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:463..469: error[DT0333]: the name of an object alias must be a static name, and a dereference is not one (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:487..490: error[DT0333]: the name of an object alias must be a static name, and this one names part of the object an access value designates, as its prefix is of an access type (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:508..513: error[DT0333]: the name of an object alias must be a static name, and this one names part of the object an access value designates, as its prefix is of an access type (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:544..558: error[DT0333]: the name of an object alias must be a static name, and this one names part of the object an access value designates, as its prefix is of an access type (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:576..580: error[DT0333]: the name of an object alias must be a static name, and this one is not, as i is a variable (LRM 6.6.2 c, 8.1)
-- CHECK-NEXT: t.vhd:598..611: error[DT0333]: the name of an object alias must be a static name, and this one is not, as i is a variable (LRM 6.6.2 c, 8.1)
-- CHECK-NOT: error
-- FILE: t.vhd
entity t is generic (g : natural := 3); end;
architecture a of t is
  type ag is access bit_vector(g downto 0);
  type al is access bit_vector(3 downto 0);
  type rr is record f : integer; end record;
  type ar is access rr;
begin
  process
    variable n : integer := 0;
    variable v9 : ag;
    variable vl : al;
    variable q : ar;
    variable i : integer := 0;
    variable v : bit_vector(3 downto 0);
    alias b14 is v9.all;
    alias bl : bit_vector is vl.all;
    alias re is q.f;
    alias ie is vl(0);
    alias se : bit_vector is vl(1 downto 0);
    alias vi is v(i);
    alias vs is v(i downto 0);
  begin
    case n is
      when b14'length => null;
      when bl'length + 10 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
