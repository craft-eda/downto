library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;

-- Packets of wide beats go through the narrowing and widening loopback and
-- must come out unchanged, under back-pressure. A lone narrowing converter
-- also sees last beats with only their low lanes kept.
entity axis_tb is
  generic (
    WIDE_BYTES   : positive := 8;
    NARROW_BYTES : positive := 2;
    PACKETS      : positive := 7
  );
end entity axis_tb;

architecture sim of axis_tb is
  constant LANES : positive := WIDE_BYTES / NARROW_BYTES;
  subtype wide_t is std_ulogic_vector(8 * WIDE_BYTES - 1 downto 0);
  subtype narrow_t is std_ulogic_vector(8 * NARROW_BYTES - 1 downto 0);

  -- Byte j of beat b of packet p.
  function stream_byte(p, b, j : natural) return std_ulogic_vector is
  begin
    return std_ulogic_vector(to_unsigned((p * 31 + b * 17 + j * 7 + 1) mod 256, 8));
  end function;

  function wide_beat(p, b : natural) return wide_t is
    variable w : wide_t;
  begin
    for j in 0 to WIDE_BYTES - 1 loop
      w(8 * j + 7 downto 8 * j) := stream_byte(p, b, j);
    end loop;
    return w;
  end function;

  -- Narrow beat (lane) k of wide beat b of packet p: bytes k * NARROW_BYTES up.
  function narrow_beat(p, b, k : natural) return narrow_t is
    variable n : narrow_t;
  begin
    for j in 0 to NARROW_BYTES - 1 loop
      n(8 * j + 7 downto 8 * j) := stream_byte(p, b, k * NARROW_BYTES + j);
    end loop;
    return n;
  end function;

  function beats(p : natural) return positive is
  begin
    return p mod 3 + 1;
  end function;

  -- Lanes kept in the last beat of packet p on the lone converter.
  function kept(p : natural) return positive is
  begin
    return p mod LANES + 1;
  end function;

  signal clk : std_ulogic := '0';
  signal rst : std_ulogic := '1';
  signal cycle : natural := 0;

  signal s_tdata, m_tdata : wide_t;
  signal m_tkeep : std_ulogic_vector(WIDE_BYTES - 1 downto 0);
  signal s_tlast, s_tvalid, s_tready : std_ulogic := '0';
  signal m_tlast, m_tvalid, m_tready : std_ulogic;

  signal d_tdata : wide_t;
  signal d_tkeep : std_ulogic_vector(WIDE_BYTES - 1 downto 0);
  signal d_tlast, d_tvalid, d_tready : std_ulogic := '0';
  signal n_tdata : narrow_t;
  signal n_tkeep : std_ulogic_vector(NARROW_BYTES - 1 downto 0);
  signal n_tlast, n_tvalid, n_tready : std_ulogic;

  signal loop_done, down_done : boolean := false;
begin
  clk <= not clk after 5 ns;
  rst <= '0' after 22 ns;

  counter : process (clk) is
  begin
    if rising_edge(clk) then
      cycle <= cycle + 1;
    end if;
  end process counter;

  -- The sinks stall on different cycles.
  m_tready <= '0' when cycle mod 5 = 2 or cycle mod 7 = 4 else '1';
  n_tready <= '0' when cycle mod 4 = 1 else '1';

  dut : entity work.axis_loopback
    generic map (WIDE_BYTES => WIDE_BYTES, NARROW_BYTES => NARROW_BYTES)
    port map (
      clk => clk, rst => rst,
      s_tdata => s_tdata, s_tlast => s_tlast, s_tvalid => s_tvalid, s_tready => s_tready,
      m_tdata => m_tdata, m_tkeep => m_tkeep, m_tlast => m_tlast, m_tvalid => m_tvalid,
      m_tready => m_tready);

  down : entity work.axis_width_conv
    generic map (IN_BYTES => WIDE_BYTES, OUT_BYTES => NARROW_BYTES)
    port map (
      clk => clk, rst => rst,
      s_tdata => d_tdata, s_tkeep => d_tkeep, s_tlast => d_tlast, s_tvalid => d_tvalid,
      s_tready => d_tready,
      m_tdata => n_tdata, m_tkeep => n_tkeep, m_tlast => n_tlast, m_tvalid => n_tvalid,
      m_tready => n_tready);

  -- Sends every packet to both converters, with a gap after every other beat.
  source : process is
  begin
    wait until rst = '0';
    for p in 0 to PACKETS - 1 loop
      for b in 0 to beats(p) - 1 loop
        wait until falling_edge(clk);
        s_tdata  <= wide_beat(p, b);
        s_tlast  <= '1' when b = beats(p) - 1 else '0';
        s_tvalid <= '1';
        wait until rising_edge(clk) and s_tready = '1';
        wait until falling_edge(clk);
        s_tvalid <= '0';
        d_tdata  <= wide_beat(p, b);
        d_tkeep  <= (others => '1');
        if b = beats(p) - 1 then
          d_tkeep <= (others => '0');
          d_tkeep(kept(p) * NARROW_BYTES - 1 downto 0) <= (others => '1');
        end if;
        d_tlast  <= '1' when b = beats(p) - 1 else '0';
        d_tvalid <= '1';
        wait until rising_edge(clk) and d_tready = '1';
        wait until falling_edge(clk);
        d_tvalid <= '0';
        if b mod 2 = 1 then
          wait until falling_edge(clk);
        end if;
      end loop;
    end loop;
    wait;
  end process source;

  loop_sink : process (clk) is
    variable p, b : natural := 0;
  begin
    if rising_edge(clk) and m_tvalid = '1' and m_tready = '1' then
      assert p < PACKETS report "loopback beat after the last packet" severity error;
      assert m_tdata = wide_beat(p, b)
        report "loopback packet " & integer'image(p) & " beat " & integer'image(b) & " is "
          & to_hstring(m_tdata) & ", expected " & to_hstring(wide_beat(p, b)) severity error;
      assert m_tkeep = (m_tkeep'range => '1') report "loopback dropped bytes" severity error;
      assert (m_tlast = '1') = (b = beats(p) - 1)
        report "loopback tlast wrong in packet " & integer'image(p) severity error;
      if b = beats(p) - 1 then
        b := 0;
        p := p + 1;
      else
        b := b + 1;
      end if;
      loop_done <= p = PACKETS;
    end if;
  end process loop_sink;

  down_sink : process (clk) is
    variable p, b, k : natural := 0;
    variable lanes_in_beat : positive;
  begin
    if rising_edge(clk) and n_tvalid = '1' and n_tready = '1' then
      assert p < PACKETS report "narrow beat after the last packet" severity error;
      lanes_in_beat := kept(p) when b = beats(p) - 1 else LANES;
      assert n_tdata = narrow_beat(p, b, k)
        report "narrow packet " & integer'image(p) & " beat " & integer'image(b) & " lane "
          & integer'image(k) & " is " & to_hstring(n_tdata) & ", expected "
          & to_hstring(narrow_beat(p, b, k)) severity error;
      assert n_tkeep = (n_tkeep'range => '1') report "narrow lane not kept" severity error;
      assert (n_tlast = '1') = (b = beats(p) - 1 and k = lanes_in_beat - 1)
        report "narrow tlast wrong in packet " & integer'image(p) severity error;
      if k < lanes_in_beat - 1 then
        k := k + 1;
      elsif b < beats(p) - 1 then
        k := 0;
        b := b + 1;
      else
        k := 0;
        b := 0;
        p := p + 1;
      end if;
      down_done <= p = PACKETS;
    end if;
  end process down_sink;

  control : process is
  begin
    wait until loop_done and down_done for 1000 * 10 ns * PACKETS;
    assert loop_done report "loopback packets missing" severity error;
    assert down_done report "narrow packets missing" severity error;
    -- Nothing more may arrive.
    for i in 1 to 20 loop
      wait until rising_edge(clk);
      assert m_tvalid = '0' and n_tvalid = '0' report "extra beats" severity error;
    end loop;
    report "axis_width_conv: PASS";
    finish;
  end process control;
end architecture sim;
