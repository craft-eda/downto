library ieee;
use ieee.std_logic_1164.all;

entity credit_gate is
  generic (CREDITS : positive := 8);
  port (
    clk       : in  std_ulogic;
    send      : in  std_ulogic;
    ack       : in  std_ulogic;
    may_send  : out std_ulogic;
    idle      : out std_ulogic
  );
end entity credit_gate;

architecture rtl of credit_gate is
  signal no_room, none_used : std_ulogic;
begin
  outstanding : entity work.sync_fifo
    generic map (DEPTH => CREDITS)
    port map (clk => clk, push => send, pop => ack, empty => none_used, full => no_room);

  may_send <= not no_room;
  idle     <= none_used;
end architecture rtl;
