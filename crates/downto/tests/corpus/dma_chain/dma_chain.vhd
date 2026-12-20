library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_bit_unsigned.all;
use ieee.numeric_std.std_match;
use work.dma_pkg.all;

-- Scatter-gather copy engine. The host fills the descriptor table and the
-- data memory through one register window, then starts the chain at `head`.
entity dma_chain is
  generic (
    SLOTS      : positive := 8;
    DATA_WORDS : positive := 64;
    WIDTH      : positive := 16
  );
  port (
    clk      : in  bit;
    rst      : in  bit;
    -- Host window: "00" + offset writes data, "01" + offset writes a descriptor.
    win_addr : in  std_ulogic_vector(ADDR_BITS + 1 downto 0);
    win_we   : in  bit;
    win_data : in  bit_vector(maximum(WIDTH, DESC_BITS) - 1 downto 0);
    rd_addr  : in  addr_t;
    rd_data  : out bit_vector(WIDTH - 1 downto 0);
    start    : in  bit;
    head     : in  addr_t;
    hold     : in  bit;
    busy     : out bit;
    done     : out bit;
    moved    : out natural
  );
end entity dma_chain;

architecture rtl of dma_chain is
  constant DATA_REGION : std_ulogic_vector := "00" & (1 to ADDR_BITS => '-');
  constant DESC_REGION : std_ulogic_vector := "01" & (1 to ADDR_BITS => '-');
  constant SLOT_BITS   : natural := bits_for(SLOTS);

  type state_t is (IDLE, FETCH, COPY, FINISH);
  signal state   : state_t := IDLE;
  signal running : bit := '0';
begin
  assert DATA_WORDS <= 2 ** ADDR_BITS and SLOTS <= 2 ** ADDR_BITS
    report "memories exceed the address space" severity failure;
  assert SLOT_BITS <= ADDR_BITS severity failure;

  engine : process (clk) is
    variable data_mem  : bit_matrix(0 to DATA_WORDS - 1, WIDTH - 1 downto 0);
    variable desc_mem  : bit_matrix(0 to SLOTS - 1, DESC_BITS - 1 downto 0);
    variable cur       : descriptor := NULL_DESC;
    variable remaining : natural range 0 to 2 ** LEN_BITS - 1 := 0;
    variable src, dst  : natural;
    variable count     : natural := 0;
    variable word      : bit_vector(WIDTH - 1 downto 0);
  begin
    if clk'event and clk = '1' then
      if win_we = '1' then
        if std_match(win_addr, DATA_REGION) then
          set_row(data_mem, to_integer(to_bitvector(win_addr(ADDR_BITS - 1 downto 0))) mod DATA_WORDS,
                  win_data(WIDTH - 1 downto 0));
        elsif std_match(win_addr, DESC_REGION) then
          set_row(desc_mem, to_integer(to_bitvector(win_addr(SLOT_BITS - 1 downto 0))) mod SLOTS,
                  win_data(DESC_BITS - 1 downto 0));
        end if;
      end if;

      if rst = '1' then
        state <= IDLE;
        count := 0;
      else
        case state is
          when IDLE =>
            if start = '1' then
              cur   := unpack(get_row(desc_mem, to_integer(head) mod SLOTS));
              count := 0;
              state <= FETCH;
            end if;
          when FETCH =>
            remaining := to_integer(cur.len);
            src       := to_integer(cur.src);
            dst       := to_integer(cur.dst);
            state     <= COPY when remaining > 0 else FINISH when cur.last = '1' else FETCH;
            if remaining = 0 and cur.last = '0' then
              cur := unpack(get_row(desc_mem, to_integer(cur.nxt) mod SLOTS));
            end if;
          when COPY =>
            word := get_row(data_mem, src mod DATA_WORDS);
            set_row(data_mem, dst mod DATA_WORDS, word);
            src       := src + 1;
            dst       := dst + 1;
            count     := count + 1;
            remaining := remaining - 1;
            if remaining = 0 then
              if cur.last = '1' then
                state <= FINISH;
              else
                cur   := unpack(get_row(desc_mem, to_integer(cur.nxt) mod SLOTS));
                state <= FETCH;
              end if;
            end if;
          when FINISH =>
            state <= IDLE when start = '0' else FINISH;
        end case;
      end if;
      moved   <= count;
      rd_data <= get_row(data_mem, to_integer(rd_addr) mod DATA_WORDS);
    end if;
  end process engine;

  running <= '1' when state = FETCH or state = COPY else '0';
  -- A held engine keeps reporting its last status.
  busy <= unaffected when hold = '1' else running;
  done <= '1' when state = FINISH else unaffected when hold = '1' else '0';
end architecture rtl;
