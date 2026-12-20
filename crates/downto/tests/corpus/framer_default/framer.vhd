-- Frames a payload buffer with the line format's preamble, start and length
-- fields. The format must be the standard one, hence `generic map (default)`.
entity framer is
  generic (
    package fmt is new work.frame_format_pkg generic map (default);
    GAP : natural := 2
  );
  port (
    clk     : in  bit;
    send    : in  bit;
    length  : in  fmt.length_t;
    data    : in  bit_vector;
    busy    : out bit;
    txd     : out bit_vector(7 downto 0);
    field   : out fmt.field_t
  );
end entity framer;

architecture rtl of framer is
  use fmt.all;
  constant PAYLOAD_BYTES : natural := data'length / 8;
  alias data_n : bit_vector(data'length - 1 downto 0) is data;
  signal index  : natural range 0 to fmt.HEADER_BYTES + fmt.MAX_PAYLOAD + GAP := 0;
  signal active : boolean := false;
begin
  assert PAYLOAD_BYTES <= fmt.MAX_PAYLOAD and data'length mod 8 = 0
    report "payload port does not fit the frame format" severity failure;

  process (clk) is
    variable f : fmt.field_t;
  begin
    if clk'event and clk = '1' then
      if not active then
        if send = '1' then
          active <= true;
          index  <= 0;
        end if;
        txd   <= x"00";
        field <= fmt.IDLE;
      else
        f := fmt.field_at(index, length);
        field <= f;
        if f = fmt.PAYLOAD then
          txd <= data_n(8 * (index - fmt.HEADER_BYTES) + 7 downto 8 * (index - fmt.HEADER_BYTES));
        else
          txd <= fmt.header_byte(index, length);
        end if;
        if index = fmt.HEADER_BYTES + length + GAP - 1 then
          active <= false;
        end if;
        index <= index + 1;
      end if;
    end if;
  end process;

  busy <= '1' when active else '0';
end architecture rtl;

library ieee;
use ieee.numeric_bit.all;

-- Accepts any format variant, so it uses the box actual.
entity deframer is
  generic (package fmt is new work.frame_format_pkg generic map (<>));
  port (
    clk    : in  bit;
    rxd    : in  bit_vector(7 downto 0);
    locked : out boolean;
    length : out fmt.length_t
  );
end entity deframer;

architecture rtl of deframer is
  use fmt.all;
  signal syncs : natural range 0 to fmt.PREAMBLE_COUNT := 0;
  signal state : fmt.field_t := fmt.IDLE;
begin
  process (clk) is
  begin
    if clk'event and clk = '1' then
      case state is
        when fmt.IDLE | fmt.PREAMBLE =>
          if rxd = fmt.PREAMBLE_BYTE then
            if syncs < fmt.PREAMBLE_COUNT then
              syncs <= syncs + 1;
            end if;
            state <= fmt.SYNC;
          elsif rxd = fmt.START_BYTE and syncs = fmt.PREAMBLE_COUNT then
            state <= fmt.SOF;
          else
            syncs <= 0;
            state <= fmt.IDLE;
          end if;
        when fmt.START =>
          length <= to_integer(unsigned(rxd)) mod (fmt.MAX_PAYLOAD + 1);
          state  <= fmt.PAYLOAD;
        when others =>
          syncs <= 0;
          state <= fmt.IDLE;
      end case;
    end if;
  end process;

  locked <= state = fmt.PAYLOAD;
end architecture rtl;
