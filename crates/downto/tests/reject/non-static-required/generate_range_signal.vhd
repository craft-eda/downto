library ieee;
use ieee.std_logic_1164.all;

entity lane_bank is
  generic (LANES : positive := 4);
  port (
    clk    : in  std_ulogic;
    active : in  natural range 1 to 8;
    din    : in  std_ulogic_vector(7 downto 0);
    dout   : out std_ulogic_vector(7 downto 0)
  );
end entity lane_bank;

architecture rtl of lane_bank is
  signal regs : std_ulogic_vector(7 downto 0) := (others => '0');
begin
  lane : for i in 0 to active - 1 generate
    regs(i) <= din(i) when rising_edge(clk);
  end generate lane;
  dout <= regs;
end architecture rtl;
