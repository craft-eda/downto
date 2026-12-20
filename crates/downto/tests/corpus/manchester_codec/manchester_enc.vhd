-- Manchester transmitter. A frame starts with preamble bytes and the
-- start-of-frame delimiter when data first arrives and ends when no byte is
-- offered at a byte boundary; the line then idles low.
library ieee;
use ieee.std_logic_1164.all;
use work.line_pkg.all;

entity manchester_enc is
  generic (
    OVERSAMPLE : positive := 8  -- clocks per bit, even
  );
  port (
    clk      : in  std_ulogic;
    rst      : in  std_ulogic;
    in_data  : in  byte_t;
    in_valid : in  std_ulogic;
    in_ready : out std_ulogic;
    line_out : out std_ulogic;
    busy     : out std_ulogic
  );
end entity manchester_enc;

architecture rtl of manchester_enc is
  type state_t is (IDLE, PREAMBLE, DATA);
  signal state     : state_t := IDLE;
  signal phase     : natural range 0 to OVERSAMPLE - 1 := 0;
  signal bit_index : natural range 0 to 7 := 0;
  signal pre_count : natural range 0 to PREAMBLE_BYTES := 0;
  signal shreg     : byte_t := (others => '0');
  signal half_value : std_ulogic;
  -- Driven only while a frame is in progress; with every driver
  -- disconnected the resolved value is 'Z'.
  signal line_bus   : std_logic bus := 'Z';
  disconnect line_bus : std_logic after 0 ns;
  signal take      : std_ulogic := '0';
begin
  assert OVERSAMPLE mod 2 = 0 and OVERSAMPLE >= 4
    report "OVERSAMPLE must be even and at least 4" severity failure;

  in_ready <= take;
  busy     <= '0' when state = IDLE else '1';

  half_value <= first_half(shreg(0)) when phase < OVERSAMPLE / 2 else shreg(0);

  drive : block (state /= IDLE) is
  begin
    line_bus <= guarded half_value;
  end block drive;

  sequencer : process (clk) is
    procedure load(constant byte : in byte_t; constant next_state : in state_t) is
    begin
      shreg     <= byte;
      state     <= next_state;
      bit_index <= 0;
    end procedure load;
  begin
    if rising_edge(clk) then
      take     <= '0';
      line_out <= '0' when line_bus = 'Z' else line_bus;
      if rst = '1' then
        state <= IDLE;
        phase <= 0;
      else
        case state is
          when IDLE =>
            phase <= 0;
            if in_valid = '1' then
              pre_count <= 1;
              load(PREAMBLE_BYTE, PREAMBLE);
            end if;
          when PREAMBLE | DATA =>
            if phase /= OVERSAMPLE - 1 then
              phase <= phase + 1;
            else
              phase <= 0;
              if bit_index /= 7 then
                shreg     <= '0' & shreg(7 downto 1);
                bit_index <= bit_index + 1;
              elsif state = PREAMBLE and pre_count < PREAMBLE_BYTES then
                pre_count <= pre_count + 1;
                load(PREAMBLE_BYTE, PREAMBLE);
              elsif state = PREAMBLE then
                pre_count <= 0;
                load(SFD_BYTE, DATA);
                -- The delimiter is sent as part of the data phase but is
                -- not taken from the input.
              elsif in_valid = '1' then
                load(in_data, DATA);
                take <= '1';
              else
                state <= IDLE;
              end if;
            end if;
        end case;
      end if;
    end if;
  end process sequencer;
end architecture rtl;
