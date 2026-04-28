import { Module, Global } from '@nestjs/common';
import { JavaClientService } from './java-client.service';

@Global()
@Module({
  providers: [JavaClientService],
  exports: [JavaClientService],
})
export class JavaClientModule {}
