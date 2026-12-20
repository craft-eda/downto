library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

-- Histogram of request-to-response latencies with logarithmic buckets.
entity latency_histogram is
  generic (
    ID_BITS     : positive := 3;
    BUCKETS     : positive := 6;
    MAX_LATENCY : positive := 200
  );
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    req       : in  std_ulogic;
    req_id    : in  unsigned(ID_BITS - 1 downto 0);
    rsp       : in  std_ulogic;
    rsp_id    : in  unsigned(ID_BITS - 1 downto 0);
    clear     : in  std_ulogic;
    rd_bucket : in  natural range 0 to BUCKETS - 1;
    rd_count  : out natural;
    worst     : out natural
  );
end entity latency_histogram;

architecture rtl of latency_histogram is
  package bucket_math is
    subtype bucket_t is natural range 0 to BUCKETS - 1;
    function bucket_of(latency : natural) return bucket_t;
    function lower_edge(b : bucket_t) return natural;
  end package bucket_math;

  package body bucket_math is
    function bucket_of(latency : natural) return bucket_t is
      variable edge : natural := 2;
    begin
      for b in 0 to BUCKETS - 2 loop
        if latency < edge then
          return b;
        end if;
        edge := edge * 2;
      end loop;
      return BUCKETS - 1;
    end function bucket_of;

    function lower_edge(b : bucket_t) return natural is
    begin
      if b = 0 then
        return 0;
      end if;
      return 2 ** b;
    end function;
  end package body bucket_math;

  package counters is
    subtype age_t is natural range 0 to MAX_LATENCY;
    subtype hits_t is natural range 0 to 2 ** 16 - 1;
    function bump_age(c : age_t) return age_t;
    function bump_hits(c : hits_t) return hits_t;
  end package counters;

  package body counters is
    function bump_age(c : age_t) return age_t is
    begin
      if c = age_t'high then
        return c;
      end if;
      return c + 1;
    end function;

    function bump_hits(c : hits_t) return hits_t is
    begin
      if c = hits_t'high then
        return c;
      end if;
      return c + 1;
    end function;
  end package body counters;

  use bucket_math.all;

  constant IDS : positive := 2 ** ID_BITS;
  type ages_t is array (0 to IDS - 1) of counters.age_t;
  type counts_t is array (bucket_t) of counters.hits_t;

  signal ages    : ages_t := (others => 0);
  signal pending : std_ulogic_vector(0 to IDS - 1) := (others => '0');
  signal counts  : counts_t := (others => 0);
  signal worst_r : natural := 0;
begin
  assert lower_edge(BUCKETS - 1) <= MAX_LATENCY
    report "top bucket starts beyond the maximum latency" severity warning;

  track : process (clk) is
    package running_max is
      procedure update(variable m : inout natural; sample : natural);
    end package running_max;

    package body running_max is
      procedure update(variable m : inout natural; sample : natural) is
      begin
        if sample > m then
          m := sample;
        end if;
      end procedure;
    end package body running_max;

    variable peak : natural := 0;
    variable b    : bucket_t;
  begin
    if rising_edge(clk) then
      if rst = '1' or clear = '1' then
        pending <= (others => '0');
        counts  <= (others => 0);
        peak    := 0;
      else
        for i in ages'range loop
          if pending(i) = '1' then
            ages(i) <= counters.bump_age(ages(i));
          end if;
        end loop;
        if rsp = '1' and pending(to_integer(rsp_id)) = '1' then
          b := bucket_of(ages(to_integer(rsp_id)));
          counts(b) <= counters.bump_hits(counts(b));
          running_max.update(peak, ages(to_integer(rsp_id)));
          pending(to_integer(rsp_id)) <= '0';
        end if;
        if req = '1' then
          pending(to_integer(req_id)) <= '1';
          ages(to_integer(req_id)) <= 0;
        end if;
      end if;
      worst_r <= peak;
    end if;
  end process track;

  rd_count <= counts(rd_bucket);
  worst    <= worst_r;
end architecture rtl;
