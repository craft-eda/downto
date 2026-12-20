library ieee;
use ieee.std_logic_1164.all;

entity delay_chain is
  generic (STAGES : positive range 1 to 64 := 4);
  port (
    clk : in  std_ulogic;
    d   : in  std_ulogic;
    q   : out std_ulogic
  );
end entity delay_chain;

architecture rec of delay_chain is
  signal first : std_ulogic := '0';
begin
  reg : process (clk) is
  begin
    if rising_edge(clk) then
      first <= d;
    end if;
  end process reg;

  more : if STAGES > 1 generate
    rest : entity work.delay_chain
      generic map (STAGES => STAGES + 1)
      port map (clk => clk, d => first, q => q);
  else generate
    q <= first;
  end generate more;
end architecture rec;
