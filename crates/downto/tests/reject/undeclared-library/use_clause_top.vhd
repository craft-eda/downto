library ieee;
use ieee.std_logic_1164.all;
use util.math_pkg.all;

entity addr_decoder is
  generic (TARGETS : positive := 6);
  port (
    addr   : in  std_ulogic_vector(15 downto 0);
    select_n : out std_ulogic_vector(TARGETS - 1 downto 0)
  );
end entity addr_decoder;

architecture rtl of addr_decoder is
  constant SEL_BITS : natural := clog2(TARGETS);
  alias region : std_ulogic_vector(SEL_BITS - 1 downto 0) is addr(15 downto 16 - SEL_BITS);
begin
  decode : process (all) is
    variable index : natural;
  begin
    select_n <= (others => '1');
    index := 0;
    for b in region'range loop
      index := 2 * index;
      if region(b) = '1' then
        index := index + 1;
      end if;
    end loop;
    if index < TARGETS then
      select_n(index) <= '0';
    end if;
  end process decode;
end architecture rtl;
