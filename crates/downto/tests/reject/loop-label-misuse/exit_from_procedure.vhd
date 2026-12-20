library ieee;
use ieee.std_logic_1164.all;

entity packet_scan is
  generic (BYTES : positive := 16);
  port (
    clk    : in  std_ulogic;
    packet : in  std_ulogic_vector(8 * BYTES - 1 downto 0);
    sof_at : out natural range 0 to BYTES
  );
end entity packet_scan;

architecture rtl of packet_scan is
begin
  scan : process (clk) is
    variable pos : natural range 0 to BYTES;

    procedure check_byte(b : std_ulogic_vector(7 downto 0); i : natural) is
    begin
      if b = x"7E" then
        pos := i;
        exit byte_loop;
      end if;
    end procedure;
  begin
    if rising_edge(clk) then
      pos := BYTES;
      byte_loop : for i in 0 to BYTES - 1 loop
        check_byte(packet(8 * i + 7 downto 8 * i), i);
        exit byte_loop when pos /= BYTES;
      end loop byte_loop;
      sof_at <= pos;
    end if;
  end process scan;
end architecture rtl;
