-- Blocking two-way set-associative write-back cache with one LRU bit per
-- set. A miss writes back a dirty victim, refills the line and then
-- repeats the lookup, which hits.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.cache_pkg.all;

entity cache_2way is
  generic (
    ADDR_BITS  : positive := 12;
    SETS       : positive := 8;
    LINE_WORDS : positive := 4
  );
  port (
    clk      : in  std_ulogic;
    rst      : in  std_ulogic;
    -- processor side
    cpu_req  : in  std_ulogic;
    cpu_we   : in  std_ulogic;
    cpu_addr : in  unsigned(ADDR_BITS - 1 downto 0);
    cpu_wdat : in  word_t;
    cpu_rdat : out word_t;
    cpu_ack  : out std_ulogic;
    -- memory side
    mem_req  : out std_ulogic;
    mem_we   : out std_ulogic;
    mem_line : out natural;
    mem_wdat : out line_t(0 to LINE_WORDS - 1);
    mem_rdat : in  line_t(0 to LINE_WORDS - 1);
    mem_ack  : in  std_ulogic;
    stats    : out cache_stats_t
  );
begin
  assert is_pow2(SETS) and is_pow2(LINE_WORDS)
    report "SETS and LINE_WORDS must be powers of two" severity failure;
end entity cache_2way;

architecture rtl of cache_2way is
  type state_t is (s_idle, s_lookup, s_writeback, s_refill);

  signal state  : state_t := s_idle;
  signal meta   : meta_array(0 to SETS - 1) := (others => INVALID_SET);
  signal data   : data_array(0 to SETS * WAYS - 1)(0 to LINE_WORDS - 1);
  signal lru    : std_ulogic_vector(0 to SETS - 1) := (others => '0');
  signal addr   : natural := 0;
  signal we     : std_ulogic := '0';
  signal wdat   : word_t := (others => '0');
  signal victim : way_t := 0;
  signal count  : cache_stats_t := NO_STATS;

  function offset_of(a : natural) return natural is
  begin
    return a mod LINE_WORDS;
  end function offset_of;

  function index_of(a : natural) return natural is
  begin
    return (a / LINE_WORDS) mod SETS;
  end function index_of;

  function tag_of(a : natural) return natural is
  begin
    return a / (LINE_WORDS * SETS);
  end function tag_of;

  function slot(index : natural; way : way_t) return natural is
  begin
    return index * WAYS + way;
  end function slot;
begin
  stats <= count;

  control : process (clk) is
    variable idx, tag, off : natural;
    variable hit           : boolean;
    variable way           : way_t;
    variable evict         : way_t;
  begin
    if rising_edge(clk) then
      cpu_ack <= '0';
      if rst = '1' then
        state   <= s_idle;
        meta    <= (others => INVALID_SET);
        lru     <= (others => '0');
        mem_req <= '0';
        count   <= NO_STATS;
      else
        idx := index_of(addr);
        tag := tag_of(addr);
        off := offset_of(addr);
        case state is
          when s_idle =>
            if cpu_req = '1' then
              addr  <= to_integer(cpu_addr);
              we    <= cpu_we;
              wdat  <= cpu_wdat;
              state <= s_lookup;
            end if;

          when s_lookup =>
            hit := false;
            way := 0;
            search : for w in way_t loop
              if meta(idx)(w).valid and meta(idx)(w).tag = tag then
                hit := true;
                way := w;
                exit search;
              end if;
            end loop search;
            if hit then
              if we = '1' then
                data(slot(idx, way))(off) <= wdat;
                meta(idx)(way).dirty <= true;
              else
                cpu_rdat <= data(slot(idx, way))(off);
              end if;
              -- The other way becomes least recently used.
              lru(idx)   <= '1' when way = 0 else '0';
              cpu_ack    <= '1';
              count.hits <= count.hits + 1;
              state      <= s_idle;
            else
              evict  := 1 when lru(idx) = '1' else 0;
              victim <= evict;
              count.misses <= count.misses + 1;
              mem_req <= '1';
              if meta(idx)(evict).valid and meta(idx)(evict).dirty then
                mem_we   <= '1';
                mem_line <= meta(idx)(evict).tag * SETS + idx;
                mem_wdat <= data(slot(idx, evict));
                state    <= s_writeback;
              else
                mem_we   <= '0';
                mem_line <= addr / LINE_WORDS;
                state    <= s_refill;
              end if;
            end if;

          when s_writeback =>
            if mem_ack = '1' then
              count.writebacks <= count.writebacks + 1;
              meta(idx)(victim).dirty <= false;
              mem_we   <= '0';
              mem_line <= addr / LINE_WORDS;
              state    <= s_refill;
            end if;

          when s_refill =>
            if mem_ack = '1' then
              mem_req <= '0';
              data(slot(idx, victim)) <= mem_rdat;
              meta(idx)(victim) <= (valid => true, dirty => false, tag => tag);
              count.refills <= count.refills + 1;
              state <= s_lookup;
            end if;
        end case;
      end if;
    end if;
  end process control;
end architecture rtl;
