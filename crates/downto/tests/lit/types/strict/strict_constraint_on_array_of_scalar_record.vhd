-- LRM 5.1 can be read either way for whether a record type whose elements
-- are all scalar is unconstrained, and LRM 5.3.3 gives it no anonymous base
-- type, so an index constraint on an array of it is not the deviation
-- DT0913 of a constraint over a constrained mark: 'length of the subtype is
-- a locally static choice (LRM 9.4.2) in both modes.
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
