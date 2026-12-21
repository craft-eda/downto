-- The value of 'LAST_VALUE or 'DRIVING_VALUE of an array signal is an
-- array, so a discrete range after the attribute slices it and several
-- expressions index a multidimensional one (LRM 8.4, 8.5, 16.2.4). Typing
-- leaves the slices and the multidimensional element deferred, with
-- no diagnostic. NVC 1.23.1 accepts all of it; GHDL 6.1.0 fails with an
-- internal error.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.sv entity t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity sv is
end entity;
architecture a of sv is
  type m2 is array (0 to 1, 0 to 1) of bit;
  signal v : bit_vector(3 downto 0);
  signal m : m2;
  subtype idx is natural range 1 downto 0;
begin
  process (v, m)
    variable b : bit;
    variable w : bit_vector(1 downto 0);
  begin
    w := v'last_value(1 downto 0);
    w := v'driving_value(idx);
    w := v'last_value(v'range)(1 downto 0);
    b := m'last_value(0, 1);
  end process;
end architecture;
