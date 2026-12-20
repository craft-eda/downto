library ieee;
use ieee.std_logic_1164.all;

entity dma_ctrl is
  port (
    clk    : in  std_ulogic;
    rst    : in  std_ulogic;
    wr     : in  std_ulogic;
    wdata  : in  std_ulogic_vector(7 downto 0);
    active : out std_ulogic;
    irq_on : out std_ulogic
  );
end entity dma_ctrl;

architecture rtl of dma_ctrl is
  signal ctrl : work.dma_regs.ctrl_t := work.dma_regs.CTRL_RESET;
begin
  regs : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        ctrl <= work.dma_regs.CTRL_DEFAULT;
      elsif wr = '1' then
        ctrl <= work.dma_regs.decode(wdata);
      end if;
    end if;
  end process regs;
  active <= ctrl.enable;
  irq_on <= ctrl.irq_en;
end architecture rtl;
