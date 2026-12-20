library ieee;
use ieee.std_logic_1164.all;

package frame_types is
  type frame_t is record
    valid   : std_ulogic;
    payload : std_ulogic_vector;
  end record;
end package frame_types;

library ieee;
use ieee.std_logic_1164.all;
use work.frame_types.all;

entity frame_reg is
  port (
    clk   : in  std_ulogic;
    valid : in  std_ulogic;
    data  : in  std_ulogic_vector(63 downto 0);
    ready : out std_ulogic
  );
end entity frame_reg;

architecture rtl of frame_reg is
  signal held : frame_t;
begin
  capture : process (clk) is
  begin
    if rising_edge(clk) then
      held <= (valid => valid, payload => data);
    end if;
  end process capture;
  ready <= held.valid;
end architecture rtl;
