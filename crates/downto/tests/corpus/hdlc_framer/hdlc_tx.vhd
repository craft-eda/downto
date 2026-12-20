-- HDLC transmitter: idle flags, zero-bit stuffing, appended FCS and a
-- closing flag. Bytes are taken with a valid/ready handshake and sent least
-- significant bit first, one bit per bit_en strobe.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.hdlc_pkg.all;

entity hdlc_tx is
  port (
    clk      : in  std_ulogic;
    rst      : in  std_ulogic;
    bit_en   : in  std_ulogic;
    in_data  : in  byte_t;
    in_valid : in  std_ulogic;
    in_last  : in  std_ulogic;
    in_ready : out std_ulogic;
    tx_bit   : out std_ulogic;
    frames   : out natural
  );
end entity hdlc_tx;

architecture rtl of hdlc_tx is
  type state_t is (FLAG_BITS, DATA_BITS, FCS_BITS);
  signal state    : state_t := FLAG_BITS;
  signal shreg    : std_ulogic_vector(15 downto 0) := (others => '0');
  signal remain   : natural range 0 to 16 := 8;
  signal ones     : natural range 0 to MAX_ONES := 0;
  signal fcs      : fcs_t := FCS_INIT;
  signal is_last  : std_ulogic := '0';
  signal taken    : std_ulogic := '0';
  signal n_frames : natural := 0;
  signal line_bit : std_ulogic := '1';
begin
  in_ready <= taken;
  tx_bit   <= line_bit;
  frames   <= n_frames;

  serialise : process (clk) is
    variable b : std_ulogic;
  begin
    if rising_edge(clk) then
      taken <= '0';
      if rst = '1' then
        state    <= FLAG_BITS;
        shreg    <= x"00" & FLAG;
        remain   <= 8;
        ones     <= 0;
        n_frames <= 0;
        line_bit <= '1';
      elsif bit_en = '1' then
        if ones = MAX_ONES then
          -- Stuff a zero; the pending data bit waits.
          line_bit <= '0';
          ones     <= 0;
        else
          b        := shreg(0);
          line_bit <= b;
          shreg    <= '0' & shreg(15 downto 1);
          if state = FLAG_BITS then
            ones <= 0;
          elsif b = '1' then
            ones <= ones + 1;
          else
            ones <= 0;
          end if;
          if state = DATA_BITS then
            fcs <= fcs_bit(fcs, b);
          end if;
          if remain > 1 then
            remain <= remain - 1;
          else
            -- Decide what follows the field that has just been sent.
            case state is
              when FLAG_BITS | DATA_BITS =>
                if state = DATA_BITS and is_last = '1' then
                  state  <= FCS_BITS;
                  shreg  <= not fcs_bit(fcs, b);
                  remain <= 16;
                elsif in_valid = '1' then
                  if state = FLAG_BITS then
                    fcs <= FCS_INIT;
                  end if;
                  state   <= DATA_BITS;
                  shreg   <= x"00" & in_data;
                  is_last <= in_last;
                  taken   <= '1';
                  remain  <= 8;
                else
                  state  <= FLAG_BITS;
                  shreg  <= x"00" & FLAG;
                  remain <= 8;
                end if;
              when FCS_BITS =>
                state    <= FLAG_BITS;
                shreg    <= x"00" & FLAG;
                remain   <= 8;
                n_frames <= n_frames + 1;
            end case;
          end if;
        end if;
      end if;
    end if;
  end process serialise;
end architecture rtl;
