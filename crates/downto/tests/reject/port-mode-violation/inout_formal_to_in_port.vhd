library ieee;
use ieee.std_logic_1164.all;

entity io_cell is
  port (
    oe  : in    std_logic;
    o   : in    std_logic;
    pad : inout std_logic
  );
end entity io_cell;

architecture rtl of io_cell is
begin
  pad <= o when oe = '1' else 'Z';
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity pad_ring is
  port (
    oe    : in  std_logic;
    o     : in  std_logic;
    sense : in  std_logic;
    seen  : out std_logic
  );
end entity pad_ring;

architecture rtl of pad_ring is
  signal pad_int : std_logic;
begin
  cell : entity work.io_cell
    port map (oe => oe, o => o, pad => sense);
  seen <= pad_int and sense;
end architecture rtl;
