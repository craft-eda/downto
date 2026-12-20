library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity lookup_rom is
  generic (ADDR_BITS : positive := 4);
  port (
    clk  : in  std_ulogic;
    addr : in  std_ulogic_vector(ADDR_BITS - 1 downto 0);
    data : out std_ulogic_vector(7 downto 0)
  );
end entity lookup_rom;

architecture rtl of lookup_rom is
  type rom_t is array (0 to 2 ** ADDR_BITS - 1) of std_ulogic_vector(7 downto 0);

  function init return rom_t is
    variable r : rom_t;
  begin
    for i in r'range loop
      r(i) := std_ulogic_vector(to_unsigned((i * 29) mod 256, 8));
    end loop;
    return r;
  end function;

  constant ROM : rom_t := init;
begin
  read : process (clk) is
  begin
    if rising_edge(clk) then
      data <= ROM(to_integer(addr));
    end if;
  end process read;
end architecture rtl;
