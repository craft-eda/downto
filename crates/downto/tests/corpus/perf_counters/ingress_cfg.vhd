-- Deployment configuration: bursty ports get a deeper bucket; unlimited
-- ports bind the limiter slot to the pass-through architecture.
configuration ingress_deploy of ingress is
  for rtl
    for port_gen
      for limit(bucket_alt)
        for lim : limiter_c
          generic map (BURST => 16, REFILL => 2);
        end for;
      end for;
      for limit(open_alt)
        for lim : limiter_c
          use entity work.rate_limiter(passthrough);
        end for;
      end for;
    end for;
  end for;
end configuration ingress_deploy;
