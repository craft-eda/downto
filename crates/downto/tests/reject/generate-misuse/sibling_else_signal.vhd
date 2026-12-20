library ieee;
use ieee.std_logic_1164.all;

entity sync_stage is
  generic (REGISTERED : boolean := true);
  port (
    clk  : in  std_ulogic;
    din  : in  std_ulogic;
    dout : out std_ulogic
  );
end entity sync_stage;

architecture rtl of sync_stage is
begin
  stage : if REGISTERED generate
    signal held : std_ulogic := '0';
  begin
    capture : process (clk) is
    begin
      if rising_edge(clk) then
        held <= din;
      end if;
    end process capture;
    dout <= held;
  else generate
    dout <= held;
  end generate stage;
end architecture rtl;
