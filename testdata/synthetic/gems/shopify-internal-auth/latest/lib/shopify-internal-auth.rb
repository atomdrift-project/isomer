require 'shopify/internal/auth'
module Shopify
  module Internal
    class Auth
      def initialize(client_id:, client_secret:)
        @client_id = client_id
        @client_secret = client_secret
      end
      def token
        'internal-token'
      end
    end
  end
end
