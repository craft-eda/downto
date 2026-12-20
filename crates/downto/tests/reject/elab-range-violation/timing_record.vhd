library ieee;
use ieee.std_logic_1164.all;

package sram_timing is
  subtype cycles_t is natural range 0 to 100;
  type timing_t is record
    setup  : cycles_t;
    hold   : cycles_t;
    active : cycles_t;
  end record;
end package sram_timing;

library ieee;
use ieee.std_logic_1164.all;
use work.sram_timing.all;

entity sram_ctrl is
  generic (
    CLK_NS    : positive := 10;
    SETUP_NS  : natural := 1200;
    ACCESS_NS : natural := 70
  );
  port (
    clk   : in  std_ulogic;
    req   : in  std_ulogic;
    ack   : out std_ulogic;
    we_n  : out std_ulogic
  );
end entity sram_ctrl;

architecture rtl of sram_ctrl is
  constant T : timing_t := (setup => SETUP_NS / CLK_NS, hold => 1, active => ACCESS_NS / CLK_NS);
  signal wait_cnt : natural range 0 to 255 := 0;
begin
  fsm : process (clk) is
  begin
    if rising_edge(clk) then
      ack <= '0';
      if wait_cnt /= 0 then
        wait_cnt <= wait_cnt - 1;
        ack      <= '1' when wait_cnt = 1 else '0';
      elsif req = '1' then
        wait_cnt <= T.setup + T.active + T.hold;
      end if;
    end if;
  end process fsm;
  we_n <= '0' when wait_cnt > T.hold else '1';
end architecture rtl;
