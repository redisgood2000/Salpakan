#!/usr/bin/env perl
use strict;
use warnings;
use FindBin;
use lib "$FindBin::Bin";
use JSON::PP qw(decode_json encode_json);
use Salpakan::AI qw(choose_move);

# JSON Lines protocol v1: one request per line, one response per line.
$| = 1;
while (my $line = <STDIN>) {
    my $response;
    eval {
        my $request = decode_json($line);
        $response = choose_move($request);
        1;
    } or do {
        my $error = $@ || "unknown Perl AI error";
        $response = { protocol_version => 1, error => "$error" };
    };
    print encode_json($response), "\n";
}
