library ieee;
use ieee.std_logic_1164.all;

entity shift_reg is
  generic (DEPTH : positive := 4; WIDTH : positive := 8);
  port (
    clk  : in  std_ulogic;
    din  : in  std_ulogic_vector(WIDTH - 1 downto 0);
    dout : out std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity shift_reg;

architecture rtl of shift_reg is
  type stages_t is array (0 to DEPTH - 1) of std_ulogic_vector(WIDTH - 1 downto 0);
  signal stages : stages_t := (others => (others => '0'));
begin
  shift : process (clk) is
  begin
    if rising_edge(clk) then
      stages <= din & stages(0 to DEPTH - 2);
    end if;
  end process shift;
  dout <= stages(DEPTH - 1);
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity cdc_delay is
  port (clk : in std_ulogic; a : in std_ulogic_vector(3 downto 0); y : out std_ulogic_vector(3 downto 0));
end entity cdc_delay;

architecture rtl of cdc_delay is
begin
  line_up : entity work.shift_reg
    generic map (DEPTH => 3, WIDHT => 4)
    port map (clk => clk, din => a, dout => y);
end architecture rtl;
