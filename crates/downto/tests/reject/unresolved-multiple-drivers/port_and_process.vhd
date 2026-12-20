library ieee;
use ieee.std_logic_1164.all;

entity pulse_src is
  port (clk : in std_ulogic; p : out std_ulogic);
end entity pulse_src;

architecture rtl of pulse_src is
  signal t : std_ulogic := '0';
begin
  t <= not t when rising_edge(clk);
  p <= t;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity irq_merge is
  port (clk, ext_irq : in std_ulogic; irq : out std_ulogic);
end entity irq_merge;

architecture rtl of irq_merge is
  signal line_irq : std_ulogic;
begin
  timer : entity work.pulse_src port map (clk => clk, p => line_irq);

  external : process (ext_irq) is
  begin
    line_irq <= ext_irq;
  end process external;

  irq <= line_irq;
end architecture rtl;
