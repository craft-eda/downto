library ieee;
use ieee.std_logic_1164.all;

entity dual_capture is
  port (
    clocks : in  std_ulogic_vector(1 downto 0);
    din    : in  std_ulogic_vector(7 downto 0);
    dout   : out std_ulogic_vector(7 downto 0)
  );
end entity dual_capture;

architecture rtl of dual_capture is
  signal held : std_ulogic_vector(7 downto 0) := (others => '0');
begin
  capture : process (clocks) is
  begin
    if rising_edge(clocks) then
      held <= din;
    end if;
  end process capture;

  dout <= held;
end architecture rtl;

-- Only clocks(0) is used today; clocks(1) is reserved for the second
-- capture domain on the next board revision.
