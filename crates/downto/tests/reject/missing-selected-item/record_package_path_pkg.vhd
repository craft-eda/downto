library ieee;
use ieee.std_logic_1164.all;

package dma_regs is
  type ctrl_t is record
    enable : std_ulogic;
    irq_en : std_ulogic;
    burst  : natural range 1 to 16;
  end record;
  constant CTRL_RESET : ctrl_t := (enable => '0', irq_en => '0', burst => 4);
  function decode(word : std_ulogic_vector(7 downto 0)) return ctrl_t;
end package dma_regs;

package body dma_regs is
  function decode(word : std_ulogic_vector(7 downto 0)) return ctrl_t is
  begin
    return (enable => word(0), irq_en => word(1), burst => 1 + 7 * boolean'pos(word(2) = '1'));
  end function;
end package body dma_regs;
