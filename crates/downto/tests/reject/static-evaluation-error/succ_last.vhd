library ieee;
use ieee.std_logic_1164.all;

package boot_seq is
  type boot_phase is (POWER_ON, CLOCKS, MEMORY, FIRMWARE, RUNNING);
  constant FIRST_PHASE : boot_phase := POWER_ON;
  constant AFTER_LAST  : boot_phase := boot_phase'succ(RUNNING);
end package boot_seq;

library ieee;
use ieee.std_logic_1164.all;
use work.boot_seq.all;

entity boot_ctrl is
  port (
    clk, rst : in  std_ulogic;
    ready    : in  std_ulogic;
    is_up    : out std_ulogic
  );
end entity boot_ctrl;

architecture rtl of boot_ctrl is
  signal phase : boot_phase := FIRST_PHASE;
begin
  step : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        phase <= FIRST_PHASE;
      elsif ready = '1' and phase /= RUNNING then
        phase <= boot_phase'succ(phase);
      end if;
    end if;
  end process step;
  is_up <= '1' when phase = RUNNING else '0';
end architecture rtl;
