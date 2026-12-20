library ieee;
use ieee.std_logic_1164.all;

entity dma_ctl is
  port (
    clk   : in  std_ulogic;
    start : in  std_ulogic;
    done  : out std_ulogic
  );
end entity dma_ctl;

architecture rtl of dma_ctl is
  signal busy  : std_ulogic := '0';
  signal count : natural range 0 to 15 := 0;

  procedure begin_transfer(signal flag : out std_ulogic; signal n : out natural) is
  begin
    busy <= '1';
    n <= 15;
  end procedure;
begin
  run : process (clk) is
  begin
    if rising_edge(clk) then
      if start = '1' and busy = '0' then
        begin_transfer(busy, count);
      elsif count > 0 then
        count <= count - 1;
      else
        busy <= '0';
      end if;
    end if;
  end process run;
  done <= not busy;
end architecture rtl;
