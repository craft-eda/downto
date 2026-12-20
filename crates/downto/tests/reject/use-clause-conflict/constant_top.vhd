use work.uart_cfg.all;
use work.spi_cfg.all;

entity serial_bridge is
  port (
    clk       : in  bit;
    uart_byte : in  bit_vector(7 downto 0);
    uart_vld  : in  bit;
    spi_word  : out bit_vector(15 downto 0);
    spi_vld   : out bit
  );
end entity serial_bridge;

architecture rtl of serial_bridge is
  signal low_half : boolean := true;
  signal staging  : bit_vector(7 downto 0);
begin
  pack : process (clk) is
  begin
    if clk'event and clk = '1' then
      spi_vld <= '0';
      if uart_vld = '1' then
        if low_half then
          staging <= uart_byte;
        else
          spi_word <= uart_byte & staging(WIDTH - 1 downto 0);
          spi_vld  <= '1';
        end if;
        low_half <= not low_half;
      end if;
    end if;
  end process pack;
end architecture rtl;
