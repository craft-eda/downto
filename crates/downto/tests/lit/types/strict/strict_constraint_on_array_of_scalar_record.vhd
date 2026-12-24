-- A record type whose elements are all scalar has no subelement to
-- constrain, and a constraint on an array of it imposes nothing on its
-- elements (LRM 5.1, 5.3.3): the subtype is as static as its index
-- constraint, so 'length is a locally static choice (LRM 9.4.2), with and
-- without --strict.
-- RUN: downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: DT0
-- FILE: t.vhd
entity e is
end entity;
architecture a of e is
  type rs is record
    f : integer;
    g : bit;
  end record;
  type ars is array (natural range <>) of rs;
  subtype s is ars(0 to 1);
  type fixed is array (0 to 3) of rs;
begin
  process
    variable v : s;
    variable w : ars(0 to 2);
    variable n : integer := 0;
  begin
    case n is
      when s'length => null;
      when v'length + 10 => null;
      when w'length + 20 => null;
      when fixed'length + 30 => null;
      when others => null;
    end case;
    wait;
  end process;
end architecture;
