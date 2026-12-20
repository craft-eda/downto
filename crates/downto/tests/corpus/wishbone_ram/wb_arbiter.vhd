-- Round-robin arbiter for MASTERS Wishbone masters sharing one slave. A
-- grant is held for as long as the granted master keeps cyc asserted.
library wb_lib;
context wb_lib.wb_ctx;

entity wb_arbiter is
  generic (
    MASTERS : positive := 2
  );
  port (
    clk     : in  std_ulogic;
    rst     : in  std_ulogic;
    m_in    : in  wb_m2s_array(0 to MASTERS - 1);
    m_out   : out wb_s2m_array(0 to MASTERS - 1);
    s_out   : out wb_m2s_t;
    s_in    : in  wb_s2m_t;
    granted : out natural range 0 to MASTERS - 1
  );
end entity wb_arbiter;

architecture rtl of wb_arbiter is
  signal owner  : natural range 0 to MASTERS - 1 := 0;
  signal locked : boolean := false;
begin
  granted <= owner;

  choose : process (clk) is
    variable candidate : natural;
  begin
    if rising_edge(clk) then
      if rst = '1' then
        owner  <= 0;
        locked <= false;
      elsif locked then
        if m_in(owner).cyc = '0' then
          locked <= false;
        end if;
      else
        rotate : for step in 1 to MASTERS loop
          candidate := (owner + step) mod MASTERS;
          if m_in(candidate).cyc = '1' then
            owner  <= candidate;
            locked <= true;
            exit rotate;
          end if;
        end loop rotate;
      end if;
    end if;
  end process choose;

  route : process (all) is
  begin
    s_out <= WB_M2S_IDLE;
    for m in m_out'range loop
      m_out(m) <= (ack => '0', err => '0', dat => s_in.dat);
    end loop;
    if locked then
      s_out <= m_in(owner);
      m_out(owner) <= s_in;
    end if;
  end process route;
end architecture rtl;
