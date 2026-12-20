package boot_rom is
  type rom_t is array (0 to 15) of natural range 0 to 255;
  function checked(r : rom_t) return rom_t;
  constant IMAGE : rom_t;
end package boot_rom;

package body boot_rom is
  function checked(r : rom_t) return rom_t is
    variable sum : natural := 0;
  begin
    for i in r'range loop
      sum := sum + r(i);
    end loop;
    assert sum mod 256 = 0 report "boot image checksum is not zero" severity failure;
    return r;
  end function;

  constant IMAGE : rom_t := checked((
    16#31#, 16#C0#, 16#8E#, 16#D8#, 16#BC#, 16#00#, 16#7C#, 16#FB#,
    16#E8#, 16#10#, 16#00#, 16#EB#, 16#FE#, 16#90#, 16#90#, 16#C5#));
end package body boot_rom;

use work.boot_rom.all;

entity rom_reader is
  port (
    addr : in  natural range 0 to 15;
    data : out natural range 0 to 255
  );
end entity rom_reader;

architecture rtl of rom_reader is
begin
  data <= IMAGE(addr);
end architecture rtl;

use work.boot_rom.all;

entity rom_top is
end entity rom_top;

architecture sim of rom_top is
  signal data : natural range 0 to 255;
begin
  u : entity work.rom_reader port map (addr => 0, data => data);
end architecture sim;
