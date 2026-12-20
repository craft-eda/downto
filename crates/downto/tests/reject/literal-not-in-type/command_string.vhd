package bus_script is
  type cmd_t is ('R', 'W', 'N');
  type cmd_seq is array (natural range <>) of cmd_t;
  constant BOOT_SEQUENCE : cmd_seq := "WWRNX";
  function writes(s : cmd_seq) return natural;
end package bus_script;

package body bus_script is
  function writes(s : cmd_seq) return natural is
    variable n : natural := 0;
  begin
    for i in s'range loop
      if s(i) = 'W' then
        n := n + 1;
      end if;
    end loop;
    return n;
  end function;
end package body bus_script;

use work.bus_script.all;

entity boot_rom is
end entity boot_rom;

architecture rtl of boot_rom is
  constant WRITE_COUNT : natural := writes(BOOT_SEQUENCE);
begin
  assert WRITE_COUNT = 2 severity failure;
end architecture rtl;
