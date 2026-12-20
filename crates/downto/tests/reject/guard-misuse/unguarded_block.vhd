library ieee;
use ieee.std_logic_1164.all;

entity addr_latch is
  port (
    ale  : in  std_ulogic;
    ad   : in  std_ulogic_vector(7 downto 0);
    addr : out std_ulogic_vector(7 downto 0)
  );
end entity addr_latch;

architecture rtl of addr_latch is
  signal latched : std_ulogic_vector(7 downto 0) := (others => '0');
begin
  capture : block is
  begin
    latched <= guarded ad;
  end block capture;

  addr <= latched;

  trace : process (latched) is
  begin
    report "address latched";
  end process trace;
end architecture rtl;
