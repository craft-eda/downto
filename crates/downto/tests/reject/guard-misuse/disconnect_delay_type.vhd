library ieee;
use ieee.std_logic_1164.all;

entity ack_merge is
  port (
    sel_mem, sel_io : in  std_ulogic;
    ack_mem, ack_io : in  std_ulogic;
    ack             : out std_ulogic
  );
end entity ack_merge;

architecture rtl of ack_merge is
  signal ack_bus : std_logic bus;
  disconnect ack_bus : std_logic after 3;
begin
  mem : block (sel_mem = '1') is
  begin
    ack_bus <= guarded ack_mem;
  end block mem;

  io : block (sel_io = '1') is
  begin
    ack_bus <= guarded ack_io;
  end block io;

  ack <= ack_bus;
end architecture rtl;
