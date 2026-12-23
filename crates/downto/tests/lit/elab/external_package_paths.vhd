-- A package pathname names a library, a package or package instance in
-- it, and an object of that package (LRM 8.7): a constant of a package,
-- a constant of an instance of a generic package, whose value comes from
-- the instance's actuals, and a signal of a package, which processes may
-- be sensitive to. Package objects are elaborated before the design, so
-- reading one during elaboration is always in order.
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant w : natural = 12
-- CHECK-NEXT:   constant d : natural = 10
-- CHECK-NEXT:   signal bus_s : bit_vector(11 downto 0)
-- CHECK-NEXT:   signal wide : bit_vector(9 downto 0)
-- CHECK-NEXT:   external constant @work.params.width : natural -> @work.params.width
-- CHECK-NEXT:   external constant @work.sized5.double : natural -> @work.sized5.double
-- CHECK-NEXT:   external signal @work.params.enable : bit -> @work.params.enable
-- CHECK-NEXT:   watch: process
-- CHECK-NEXT:     sensitivity @work.params.enable
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package params is
  constant WIDTH : natural := 12;
  signal enable : bit;
end package;

package sized is
  generic (N : natural);
  constant DOUBLE : natural := 2 * N;
  type table is array (0 to N - 1) of natural;
  constant ZEROS : table := (others => 0);
end package;

package sized5 is new work.sized generic map (N => 5);

entity top is
end entity;
architecture rtl of top is
  constant W : natural := << constant @work.params.width : natural >>;
  constant D : natural := << constant @work.sized5.double : natural >>;
  signal bus_s : bit_vector(W - 1 downto 0);
  signal wide : bit_vector(D - 1 downto 0);
begin
  watch : process (<< signal @work.params.enable : bit >>) is
  begin
  end process;
end architecture;
