library ieee;
use ieee.std_logic_1164.all;

entity irq_merge is
  port (
    clk      : in  std_ulogic;
    timer    : in  std_ulogic;
    uart     : in  std_ulogic;
    gpio     : in  std_ulogic_vector(3 downto 0);
    irq      : out std_ulogic;
    irq_gpio : out std_ulogic
  );
end entity irq_merge;

architecture rtl of irq_merge is
  signal periph_irq : std_ulogic;
begin
  gpio_irqs : block is
    signal gpio_any : std_ulogic := '0';
  begin
    process (clk) is
    begin
      if rising_edge(clk) then
        gpio_any <= or gpio;
      end if;
    end process;
    irq_gpio <= gpio_any;
  end block gpio_irqs;

  periph_irq <= timer or uart or gpio_any;
  irq <= periph_irq;
end architecture rtl;
