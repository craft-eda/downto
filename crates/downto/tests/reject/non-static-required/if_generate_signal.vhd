library ieee;
use ieee.std_logic_1164.all;

entity opt_pipe is
  generic (REGISTERED : boolean := true);
  port (
    clk    : in  std_ulogic;
    bypass : in  std_ulogic;
    d      : in  std_ulogic_vector(15 downto 0);
    q      : out std_ulogic_vector(15 downto 0)
  );
end entity opt_pipe;

architecture rtl of opt_pipe is
begin
  with_reg : if bypass = '0' generate
    q <= d when rising_edge(clk);
  else without_reg : generate
    q <= d;
  end generate with_reg;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity pipe_top is
end entity pipe_top;

architecture sim of pipe_top is
  signal clk, bypass : std_ulogic := '0';
  signal d, q        : std_ulogic_vector(15 downto 0) := (others => '0');
begin
  u : entity work.opt_pipe port map (clk => clk, bypass => bypass, d => d, q => q);
end architecture sim;
