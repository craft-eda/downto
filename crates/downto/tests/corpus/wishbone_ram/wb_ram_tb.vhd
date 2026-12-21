-- Two Wishbone masters share a RAM through the arbiter. Each fills its own
-- region with byte-masked writes and checks it against a local reference.
library wb_lib;
context wb_lib.wb_ctx;
use wb_lib.wb_bfm_pkg.all;

entity wb_ram_tb is
  generic (
    DEPTH       : positive := 128;
    WAIT_STATES : natural  := 1;
    WORDS       : positive := 24
  );
end entity wb_ram_tb;

architecture sim of wb_ram_tb is
  constant MASTERS : positive := 2;

  signal clk     : std_ulogic := '0';
  signal rst     : std_ulogic := '1';
  signal m_req   : wb_m2s_array(0 to MASTERS - 1) := (others => WB_M2S_IDLE);
  signal m_rsp   : wb_s2m_array(0 to MASTERS - 1);
  signal s_req   : wb_m2s_t;
  signal s_rsp   : wb_s2m_t;
  signal granted : natural range 0 to MASTERS - 1;
  signal done    : std_ulogic_vector(0 to MASTERS - 1) := (others => '0');
begin
  clk <= not clk after 5 ns when done /= (done'range => '1') else '0';
  rst <= '0' after 25 ns;

  arbiter : entity wb_lib.wb_arbiter
    generic map (MASTERS => MASTERS)
    port map (clk => clk, rst => rst, m_in => m_req, m_out => m_rsp, s_out => s_req,
              s_in => s_rsp, granted => granted);

  ram : entity wb_lib.wb_ram
    generic map (DEPTH => DEPTH, WAIT_STATES => WAIT_STATES)
    port map (clk => clk, rst => rst, m2s => s_req, s2m => s_rsp);

  postponed assert not (s_rsp.ack = '1' and s_rsp.err = '1')
    report "slave raised ack and err together" severity failure;

  gen_master : for m in 0 to MASTERS - 1 generate
    traffic : process is
      constant BASE : natural := m * (DEPTH / MASTERS);
      type ref_t is array (0 to WORDS - 1) of word_t;
      variable ref   : ref_t := (others => (others => '0'));
      variable data  : word_t;
      variable sel   : sel_t;
      variable error : boolean;
    begin
      wait until rst = '0';
      for pass in 0 to 2 loop
        for w in 0 to WORDS - 1 loop
          data := std_ulogic_vector(to_unsigned((m + 1) * 1000 + pass * 100 + w, 32));
          sel  := std_ulogic_vector(to_unsigned((w + pass) mod 15 + 1, 4));
          wb_write(clk, m_req(m), m_rsp(m), BASE + w, data, error, sel => sel);
          assert not error report "unexpected write error" severity failure;
          ref(w) := merge(ref(w), data, sel);
        end loop;
      end loop;
      for w in WORDS - 1 downto 0 loop
        wb_read(clk => clk, m2s => m_req(m), s2m => m_rsp(m), addr => BASE + w,
                data => data, error => error);
        assert not error severity failure;
        assert data = ref(w)
          report "master " & integer'image(m) & " word " & integer'image(w) & ": "
            & to_hstring(data) & " /= " & to_hstring(ref(w))
          severity failure;
      end loop;
      wb_read(clk, m_req(m), m_rsp(m), DEPTH + m, data, error);
      assert error report "out-of-range read was acknowledged" severity failure;
      done(m) <= '1';
      wait;
    end process traffic;
  end generate gen_master;

  finish : process is
  begin
    wait until done = (done'range => '1');
    report "wishbone_ram: PASS";
    wait for 10 ns;
    std.env.finish;
  end process finish;
end architecture sim;
