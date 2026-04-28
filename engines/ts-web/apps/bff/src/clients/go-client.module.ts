import { Module, Global } from '@nestjs/common';
import { GoClientService } from './go-client.service';

@Global()
@Module({
  providers: [GoClientService],
  exports: [GoClientService],
})
export class GoClientModule {}
