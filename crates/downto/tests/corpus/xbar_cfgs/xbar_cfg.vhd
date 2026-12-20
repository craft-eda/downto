-- Production build: the maintenance arbiter stays unbound and every output
-- queue is trimmed to two entries.
configuration xbar_prod of xbar is
  for structural
    for spare : req_arbiter_c
      use open;
    end for;
    for out_port
      for q : out_queue
        use entity work.out_queue(rtl) generic map (DEPTH => 2);
      end for;
    end for;
  end for;
end configuration xbar_prod;

-- Lab build: the maintenance arbiter is live and output 0 has no queue.
configuration xbar_lab of xbar is
  for structural
    for spare : req_arbiter_c
      use entity work.req_arbiter(fixed);
    end for;
    for out_port(0)
      for q : out_queue
        use entity work.out_queue(rtl) generic map (DEPTH => 0);
      end for;
    end for;
    for out_port(1 to 3)
      for q : out_queue
        use entity work.out_queue(rtl) generic map (DEPTH => 1);
      end for;
    end for;
  end for;
end configuration xbar_lab;
