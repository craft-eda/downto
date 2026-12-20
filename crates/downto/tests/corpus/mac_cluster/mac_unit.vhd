library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package mac_types is
  type signed_array is array (natural range <>) of signed;
end package mac_types;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity mac_unit is
  generic (
    WIDTH    : positive;
    ACC_BITS : positive;
    SATURATE : boolean := false
  );
  port (
    clk      : in  std_ulogic;
    clr      : in  std_ulogic;
    a, b     : in  signed(WIDTH - 1 downto 0);
    acc      : out signed(ACC_BITS - 1 downto 0);
    overflow : out std_ulogic
  );
begin
  assert ACC_BITS >= 2 * WIDTH report "accumulator narrower than a product" severity failure;
end entity mac_unit;

architecture rtl of mac_unit is
  constant MAX   : signed(ACC_BITS - 1 downto 0) := '0' & signed'(ACC_BITS - 2 downto 0 => '1');
  signal acc_r   : signed(ACC_BITS - 1 downto 0) := (others => '0');
begin
  step : process (clk) is
    variable sum : signed(ACC_BITS downto 0);
  begin
    if rising_edge(clk) then
      if clr then
        acc_r    <= (others => '0');
        overflow <= '0';
      else
        sum := resize(acc_r, ACC_BITS + 1) + resize(a * b, ACC_BITS + 1);
        if sum(ACC_BITS) /= sum(ACC_BITS - 1) then
          overflow <= '1';
          if SATURATE then
            acc_r <= MAX when sum(ACC_BITS) = '0' else not MAX;
          else
            acc_r <= sum(ACC_BITS - 1 downto 0);
          end if;
        else
          acc_r <= sum(ACC_BITS - 1 downto 0);
        end if;
      end if;
    end if;
  end process step;

  acc <= acc_r;
end architecture rtl;
