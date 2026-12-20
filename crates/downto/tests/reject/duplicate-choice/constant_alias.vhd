package bus_codes is
  constant CMD_READ  : natural := 1;
  constant CMD_WRITE : natural := 2;
  constant CMD_FLUSH : natural := 3;
  constant CMD_SYNC  : natural := 2;
end package bus_codes;

use work.bus_codes.all;

entity cmd_decoder is
  port (
    cmd      : in  natural range 0 to 7;
    do_read  : out bit;
    do_write : out bit;
    do_other : out bit
  );
end entity cmd_decoder;

architecture rtl of cmd_decoder is
begin
  decode : process (cmd) is
  begin
    do_read  <= '0';
    do_write <= '0';
    do_other <= '0';
    case cmd is
      when CMD_READ             => do_read  <= '1';
      when CMD_WRITE            => do_write <= '1';
      when CMD_FLUSH | CMD_SYNC => do_other <= '1';
      when others               => null;
    end case;
  end process decode;
end architecture rtl;
