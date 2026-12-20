library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity byte_ram is
  generic (
    ADDR_BITS : positive := 10;
    DATA_BITS : positive := 32
  );
  port (
    clk     : in  std_ulogic;
    en      : in  std_ulogic;
    byte_we : in  std_ulogic_vector(DATA_BITS / 8 - 1 downto 0);
    addr    : in  unsigned(ADDR_BITS - 1 downto 0);
    wdata   : in  std_ulogic_vector(DATA_BITS - 1 downto 0);
    rdata   : out std_ulogic_vector(DATA_BITS - 1 downto 0)
  );
end entity byte_ram;

architecture rtl of byte_ram is
  constant BYTES : positive := DATA_BITS / 8;
  subtype byte_t is std_ulogic_vector(7 downto 0);
  type lane_t is array (0 to 2 ** ADDR_BITS - 1) of byte_t;
  type lanes_t is array (0 to BYTES - 1) of lane_t;
  signal lanes : lanes_t;
begin
  assert DATA_BITS mod 8 = 0 report "DATA_BITS must be a multiple of 8" severity failure;

  lane_gen : for b in 0 to BYTES - 1 generate
    access_lane : process (clk) is
    begin
      if rising_edge(clk) and en = '1' then
        if byte_we(b) = '1' then
          lanes(b)(to_integer(addr)) <= wdata(8 * b + 7 downto 8 * b);
        end if;
        rdata(8 * b + 7 downto 8 * b) <= lanes(b)(to_integer(addr));
      end if;
    end process access_lane;
  end generate lane_gen;
end architecture rtl;
