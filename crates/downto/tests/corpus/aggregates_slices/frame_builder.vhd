library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.header_pkg.all;

entity frame_builder is
  generic (
    TAG_BITS : positive := 16;
    PORT_ID  : natural range 0 to 3 := 2
  );
  port (
    clk      : in  std_ulogic;
    load     : in  std_ulogic;
    header   : in  header_t(tag(TAG_BITS - 1 downto 0));
    frame    : out std_ulogic_vector(header_bits(TAG_BITS) + 7 downto 0);
    lanes    : out lane_vector(0 to (header_bits(TAG_BITS) + 15) / 8 - 1);
    out_port : out natural range 0 to 3
  );
end entity frame_builder;

architecture rtl of frame_builder is
  constant HEADER_BITS_C : positive := header_bits(TAG_BITS);
  signal packed  : std_ulogic_vector(HEADER_BITS_C - 1 downto 0) := (others => '0');
  signal routing : natural range 0 to 3 := 0;
begin
  build : process (clk) is
    variable bits : std_ulogic_vector(HEADER_BITS_C - 1 downto 0);
    variable sum  : std_ulogic_vector(7 downto 0);
  begin
    if rising_edge(clk) and load = '1' then
      bits := pack(header);
      sum := checksum(octet_vector(to_lanes(bits)));
      packed <= bits;
      frame <= sum & bits;
      routing <= ROUTES(PORT_ID, kind_t'pos(header.kind));
    end if;
  end process build;

  lanes <= to_lanes(packed & x"00");
  out_port <= routing;
end architecture rtl;
