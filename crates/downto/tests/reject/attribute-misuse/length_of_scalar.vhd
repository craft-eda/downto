library ieee;
use ieee.std_logic_1164.all;

entity shift_reg is
  generic (DEPTH : positive := 5);
  port (clk, din : in std_ulogic; dout : out std_ulogic);
end entity shift_reg;

architecture rtl of shift_reg is
  signal taps  : std_ulogic_vector(DEPTH - 1 downto 0) := (others => '0');
  signal index : natural range 0 to DEPTH - 1 := DEPTH - 1;
begin
  assert index'length = DEPTH report "tap index too narrow" severity failure;

  shift : process (clk) is
  begin
    if rising_edge(clk) then
      taps <= taps(DEPTH - 2 downto 0) & din;
    end if;
  end process shift;
  dout <= taps(index);
end architecture rtl;

-- The output tap is fixed today; a later revision makes it programmable.
