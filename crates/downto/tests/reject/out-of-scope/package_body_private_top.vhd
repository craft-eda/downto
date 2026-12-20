use work.crc16_pkg.all;

entity crc16_unit is
  port (
    clk   : in  bit;
    init  : in  bit;
    valid : in  bit;
    data  : in  bit_vector(7 downto 0);
    crc   : out bit_vector(15 downto 0);
    poly_out : out bit_vector(15 downto 0)
  );
end entity crc16_unit;

architecture rtl of crc16_unit is
  signal state : bit_vector(15 downto 0) := x"FFFF";
begin
  process (clk) is
  begin
    if clk'event and clk = '1' then
      if init = '1' then
        state <= x"FFFF";
      elsif valid = '1' then
        state <= crc16_update(state, data);
      end if;
    end if;
  end process;
  crc  <= state;
  poly_out <= POLY;
end architecture rtl;
