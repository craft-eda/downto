library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity moving_sum is
  generic (WINDOW : positive := 8; WIDTH : positive := 12);
  port (
    clk    : in  std_ulogic;
    valid  : in  std_ulogic;
    sample : in  unsigned(WIDTH - 1 downto 0);
    sum    : out unsigned(WIDTH + 3 downto 0)
  );
end entity moving_sum;

architecture rtl of moving_sum is
  type window_t is array (0 to WINDOW - 1) of unsigned(WIDTH - 1 downto 0);
begin
  accumulate : process (clk) is
    variable acc     : unsigned(WIDTH + 3 downto 0) := (others => '0');
    variable oldest  : natural range 0 to WINDOW - 1 := start_at;
    variable history : window_t := (others => (others => '0'));
    variable start_at : natural range 0 to WINDOW - 1 := 0;
  begin
    if rising_edge(clk) and valid = '1' then
      acc := acc - history(oldest) + sample;
      history(oldest) := sample;
      oldest := (oldest + 1) mod WINDOW;
      sum <= acc;
    end if;
  end process accumulate;
end architecture rtl;
