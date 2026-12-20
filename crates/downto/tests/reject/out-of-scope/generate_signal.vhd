library ieee;
use ieee.std_logic_1164.all;

entity parity_lanes is
  generic (LANES : positive := 4; WIDTH : positive := 8);
  port (
    clk    : in  std_ulogic;
    data   : in  std_ulogic_vector(LANES * WIDTH - 1 downto 0);
    parity : out std_ulogic_vector(LANES - 1 downto 0);
    any    : out std_ulogic
  );
end entity parity_lanes;

architecture rtl of parity_lanes is
begin
  lane_gen : for l in 0 to LANES - 1 generate
    signal lane_parity : std_ulogic := '0';
  begin
    process (clk) is
    begin
      if rising_edge(clk) then
        lane_parity <= xor data((l + 1) * WIDTH - 1 downto l * WIDTH);
      end if;
    end process;
    parity(l) <= lane_parity;
  end generate lane_gen;

  any <= lane_parity;
end architecture rtl;
