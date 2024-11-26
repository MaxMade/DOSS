; ModuleID = 'test.bc'
source_filename = "llvm-link"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@petrinet_CHECKSUM = dso_local constant i64 0, align 8
@petrinet_P1_is_marked = dso_local global i32 0, align 4
@petrinet_P3_is_marked = dso_local global i32 0, align 4
@petrinet_P1_marking_member_0 = dso_local global [3 x i64] zeroinitializer, align 16
@petrinet_P3_marking_member_0 = dso_local global [6 x i64] zeroinitializer, align 16
@petrinet_P2_is_marked = dso_local global i32 0, align 4
@petrinet_P2_marking_member_0 = dso_local global [5 x i64] zeroinitializer, align 16

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @petrinet_main() #0 {
  %1 = alloca i32, align 4
  %2 = alloca i64, align 8
  %3 = alloca i64, align 8
  %4 = alloca i64, align 8
  %5 = alloca i64, align 8
  %6 = alloca i64, align 8
  %7 = alloca i64, align 8
  %8 = alloca i64, align 8
  %9 = alloca i64, align 8
  %10 = alloca i64, align 8
  %11 = alloca i64, align 8
  %12 = alloca i64, align 8
  %13 = alloca i64, align 8
  %14 = alloca i64, align 8
  %15 = alloca i64, align 8
  %16 = alloca i64, align 8
  %17 = alloca i64, align 8
  %18 = alloca i64, align 8
  %19 = alloca i64, align 8
  %20 = alloca i64, align 8
  %21 = alloca i64, align 8
  %22 = alloca i64, align 8
  %23 = alloca i64, align 8
  %24 = alloca i64, align 8
  %25 = alloca i64, align 8
  %26 = alloca i64, align 8
  %27 = alloca i64, align 8
  %28 = alloca i64, align 8
  %29 = alloca i64, align 8
  %30 = alloca i64, align 8
  %31 = alloca i64, align 8
  %32 = alloca i64, align 8
  %33 = alloca i64, align 8
  %34 = alloca i64, align 8
  %35 = alloca i64, align 8
  %36 = alloca i64, align 8
  %37 = alloca i64, align 8
  %38 = alloca i64, align 8
  %39 = alloca i64, align 8
  %40 = alloca i64, align 8
  %41 = alloca i64, align 8
  %42 = alloca i64, align 8
  %43 = alloca i64, align 8
  %44 = alloca i64, align 8
  %45 = alloca i64, align 8
  %46 = alloca i64, align 8
  %47 = alloca i64, align 8
  %48 = alloca i64, align 8
  %49 = alloca i64, align 8
  %50 = alloca i64, align 8
  %51 = alloca i64, align 8
  %52 = alloca i64, align 8
  %53 = alloca i64, align 8
  %54 = alloca i64, align 8
  %55 = alloca i64, align 8
  %56 = alloca i64, align 8
  %57 = alloca i64, align 8
  %58 = alloca i64, align 8
  %59 = alloca i64, align 8
  %60 = alloca i64, align 8
  %61 = alloca i64, align 8
  %62 = alloca i64, align 8
  %63 = alloca i64, align 8
  %64 = alloca i64, align 8
  %65 = alloca i64, align 8
  %66 = alloca i64, align 8
  %67 = alloca i64, align 8
  %68 = alloca i64, align 8
  %69 = alloca i64, align 8
  %70 = alloca i64, align 8
  %71 = alloca i64, align 8
  %72 = alloca i64, align 8
  %73 = alloca i64, align 8
  %74 = alloca i64, align 8
  %75 = alloca i64, align 8
  %76 = alloca i64, align 8
  %77 = alloca i64, align 8
  %78 = alloca i64, align 8
  %79 = alloca i64, align 8
  store i32 2, ptr %1, align 4
  br label %80

80:                                               ; preds = %1231, %0
  %81 = load i32, ptr %1, align 4
  %82 = icmp sgt i32 %81, 0
  br i1 %82, label %83, label %1232

83:                                               ; preds = %80
  %84 = load i32, ptr %1, align 4
  %85 = add nsw i32 %84, -1
  store i32 %85, ptr %1, align 4
  %86 = load volatile i32, ptr @petrinet_P1_is_marked, align 4
  %87 = icmp sge i32 %86, 3
  br i1 %87, label %88, label %126

88:                                               ; preds = %83
  %89 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %90 = add nsw i32 %89, 3
  %91 = icmp sle i32 %90, 6
  br i1 %91, label %92, label %126

92:                                               ; preds = %88
  %93 = load volatile i64, ptr getelementptr inbounds ([3 x i64], ptr @petrinet_P1_marking_member_0, i64 0, i64 1), align 8
  %94 = load volatile i64, ptr getelementptr inbounds ([3 x i64], ptr @petrinet_P1_marking_member_0, i64 0, i64 2), align 16
  %95 = icmp eq i64 %93, %94
  br i1 %95, label %96, label %126

96:                                               ; preds = %92
  %97 = load volatile i64, ptr @petrinet_P1_marking_member_0, align 16
  store i64 %97, ptr %2, align 8
  %98 = load volatile i64, ptr getelementptr inbounds ([3 x i64], ptr @petrinet_P1_marking_member_0, i64 0, i64 1), align 8
  store i64 %98, ptr %3, align 8
  %99 = load i64, ptr %2, align 8
  %100 = load i64, ptr %3, align 8
  %101 = icmp slt i64 %99, %100
  br i1 %101, label %102, label %125

102:                                              ; preds = %96
  %103 = load volatile i32, ptr @petrinet_P1_is_marked, align 4
  %104 = sub nsw i32 %103, 3
  store volatile i32 %104, ptr @petrinet_P1_is_marked, align 4
  %105 = load i64, ptr %2, align 8
  %106 = load i64, ptr %3, align 8
  %107 = sub nsw i64 %105, %106
  store i64 %107, ptr %4, align 8
  %108 = load i64, ptr %2, align 8
  %109 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %110 = add nsw i32 %109, 0
  %111 = sext i32 %110 to i64
  %112 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %111
  store volatile i64 %108, ptr %112, align 8
  %113 = load i64, ptr %3, align 8
  %114 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %115 = add nsw i32 %114, 1
  %116 = sext i32 %115 to i64
  %117 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %116
  store volatile i64 %113, ptr %117, align 8
  %118 = load i64, ptr %4, align 8
  %119 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %120 = add nsw i32 %119, 2
  %121 = sext i32 %120 to i64
  %122 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %121
  store volatile i64 %118, ptr %122, align 8
  %123 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %124 = add nsw i32 %123, 3
  store volatile i32 %124, ptr @petrinet_P3_is_marked, align 4
  br label %125

125:                                              ; preds = %102, %96
  br label %126

126:                                              ; preds = %125, %92, %88, %83
  %127 = load volatile i32, ptr @petrinet_P1_is_marked, align 4
  %128 = icmp sge i32 %127, 3
  br i1 %128, label %129, label %167

129:                                              ; preds = %126
  %130 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %131 = add nsw i32 %130, 3
  %132 = icmp sle i32 %131, 6
  br i1 %132, label %133, label %167

133:                                              ; preds = %129
  %134 = load volatile i64, ptr getelementptr inbounds ([3 x i64], ptr @petrinet_P1_marking_member_0, i64 0, i64 2), align 16
  %135 = load volatile i64, ptr getelementptr inbounds ([3 x i64], ptr @petrinet_P1_marking_member_0, i64 0, i64 1), align 8
  %136 = icmp eq i64 %134, %135
  br i1 %136, label %137, label %167

137:                                              ; preds = %133
  %138 = load volatile i64, ptr @petrinet_P1_marking_member_0, align 16
  store i64 %138, ptr %5, align 8
  %139 = load volatile i64, ptr getelementptr inbounds ([3 x i64], ptr @petrinet_P1_marking_member_0, i64 0, i64 2), align 16
  store i64 %139, ptr %6, align 8
  %140 = load i64, ptr %5, align 8
  %141 = load i64, ptr %6, align 8
  %142 = icmp slt i64 %140, %141
  br i1 %142, label %143, label %166

143:                                              ; preds = %137
  %144 = load volatile i32, ptr @petrinet_P1_is_marked, align 4
  %145 = sub nsw i32 %144, 3
  store volatile i32 %145, ptr @petrinet_P1_is_marked, align 4
  %146 = load i64, ptr %5, align 8
  %147 = load i64, ptr %6, align 8
  %148 = sub nsw i64 %146, %147
  store i64 %148, ptr %7, align 8
  %149 = load i64, ptr %5, align 8
  %150 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %151 = add nsw i32 %150, 0
  %152 = sext i32 %151 to i64
  %153 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %152
  store volatile i64 %149, ptr %153, align 8
  %154 = load i64, ptr %6, align 8
  %155 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %156 = add nsw i32 %155, 1
  %157 = sext i32 %156 to i64
  %158 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %157
  store volatile i64 %154, ptr %158, align 8
  %159 = load i64, ptr %7, align 8
  %160 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %161 = add nsw i32 %160, 2
  %162 = sext i32 %161 to i64
  %163 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %162
  store volatile i64 %159, ptr %163, align 8
  %164 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %165 = add nsw i32 %164, 3
  store volatile i32 %165, ptr @petrinet_P3_is_marked, align 4
  br label %166

166:                                              ; preds = %143, %137
  br label %167

167:                                              ; preds = %166, %133, %129, %126
  %168 = load volatile i32, ptr @petrinet_P1_is_marked, align 4
  %169 = icmp sge i32 %168, 3
  br i1 %169, label %170, label %208

170:                                              ; preds = %167
  %171 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %172 = add nsw i32 %171, 3
  %173 = icmp sle i32 %172, 6
  br i1 %173, label %174, label %208

174:                                              ; preds = %170
  %175 = load volatile i64, ptr @petrinet_P1_marking_member_0, align 16
  %176 = load volatile i64, ptr getelementptr inbounds ([3 x i64], ptr @petrinet_P1_marking_member_0, i64 0, i64 2), align 16
  %177 = icmp eq i64 %175, %176
  br i1 %177, label %178, label %208

178:                                              ; preds = %174
  %179 = load volatile i64, ptr getelementptr inbounds ([3 x i64], ptr @petrinet_P1_marking_member_0, i64 0, i64 1), align 8
  store i64 %179, ptr %8, align 8
  %180 = load volatile i64, ptr @petrinet_P1_marking_member_0, align 16
  store i64 %180, ptr %9, align 8
  %181 = load i64, ptr %8, align 8
  %182 = load i64, ptr %9, align 8
  %183 = icmp slt i64 %181, %182
  br i1 %183, label %184, label %207

184:                                              ; preds = %178
  %185 = load volatile i32, ptr @petrinet_P1_is_marked, align 4
  %186 = sub nsw i32 %185, 3
  store volatile i32 %186, ptr @petrinet_P1_is_marked, align 4
  %187 = load i64, ptr %8, align 8
  %188 = load i64, ptr %9, align 8
  %189 = sub nsw i64 %187, %188
  store i64 %189, ptr %10, align 8
  %190 = load i64, ptr %8, align 8
  %191 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %192 = add nsw i32 %191, 0
  %193 = sext i32 %192 to i64
  %194 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %193
  store volatile i64 %190, ptr %194, align 8
  %195 = load i64, ptr %9, align 8
  %196 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %197 = add nsw i32 %196, 1
  %198 = sext i32 %197 to i64
  %199 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %198
  store volatile i64 %195, ptr %199, align 8
  %200 = load i64, ptr %10, align 8
  %201 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %202 = add nsw i32 %201, 2
  %203 = sext i32 %202 to i64
  %204 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %203
  store volatile i64 %200, ptr %204, align 8
  %205 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %206 = add nsw i32 %205, 3
  store volatile i32 %206, ptr @petrinet_P3_is_marked, align 4
  br label %207

207:                                              ; preds = %184, %178
  br label %208

208:                                              ; preds = %207, %174, %170, %167
  %209 = load volatile i32, ptr @petrinet_P1_is_marked, align 4
  %210 = icmp sge i32 %209, 3
  br i1 %210, label %211, label %249

211:                                              ; preds = %208
  %212 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %213 = add nsw i32 %212, 3
  %214 = icmp sle i32 %213, 6
  br i1 %214, label %215, label %249

215:                                              ; preds = %211
  %216 = load volatile i64, ptr getelementptr inbounds ([3 x i64], ptr @petrinet_P1_marking_member_0, i64 0, i64 2), align 16
  %217 = load volatile i64, ptr @petrinet_P1_marking_member_0, align 16
  %218 = icmp eq i64 %216, %217
  br i1 %218, label %219, label %249

219:                                              ; preds = %215
  %220 = load volatile i64, ptr getelementptr inbounds ([3 x i64], ptr @petrinet_P1_marking_member_0, i64 0, i64 1), align 8
  store i64 %220, ptr %11, align 8
  %221 = load volatile i64, ptr getelementptr inbounds ([3 x i64], ptr @petrinet_P1_marking_member_0, i64 0, i64 2), align 16
  store i64 %221, ptr %12, align 8
  %222 = load i64, ptr %11, align 8
  %223 = load i64, ptr %12, align 8
  %224 = icmp slt i64 %222, %223
  br i1 %224, label %225, label %248

225:                                              ; preds = %219
  %226 = load volatile i32, ptr @petrinet_P1_is_marked, align 4
  %227 = sub nsw i32 %226, 3
  store volatile i32 %227, ptr @petrinet_P1_is_marked, align 4
  %228 = load i64, ptr %11, align 8
  %229 = load i64, ptr %12, align 8
  %230 = sub nsw i64 %228, %229
  store i64 %230, ptr %13, align 8
  %231 = load i64, ptr %11, align 8
  %232 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %233 = add nsw i32 %232, 0
  %234 = sext i32 %233 to i64
  %235 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %234
  store volatile i64 %231, ptr %235, align 8
  %236 = load i64, ptr %12, align 8
  %237 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %238 = add nsw i32 %237, 1
  %239 = sext i32 %238 to i64
  %240 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %239
  store volatile i64 %236, ptr %240, align 8
  %241 = load i64, ptr %13, align 8
  %242 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %243 = add nsw i32 %242, 2
  %244 = sext i32 %243 to i64
  %245 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %244
  store volatile i64 %241, ptr %245, align 8
  %246 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %247 = add nsw i32 %246, 3
  store volatile i32 %247, ptr @petrinet_P3_is_marked, align 4
  br label %248

248:                                              ; preds = %225, %219
  br label %249

249:                                              ; preds = %248, %215, %211, %208
  %250 = load volatile i32, ptr @petrinet_P1_is_marked, align 4
  %251 = icmp sge i32 %250, 3
  br i1 %251, label %252, label %290

252:                                              ; preds = %249
  %253 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %254 = add nsw i32 %253, 3
  %255 = icmp sle i32 %254, 6
  br i1 %255, label %256, label %290

256:                                              ; preds = %252
  %257 = load volatile i64, ptr @petrinet_P1_marking_member_0, align 16
  %258 = load volatile i64, ptr getelementptr inbounds ([3 x i64], ptr @petrinet_P1_marking_member_0, i64 0, i64 1), align 8
  %259 = icmp eq i64 %257, %258
  br i1 %259, label %260, label %290

260:                                              ; preds = %256
  %261 = load volatile i64, ptr getelementptr inbounds ([3 x i64], ptr @petrinet_P1_marking_member_0, i64 0, i64 2), align 16
  store i64 %261, ptr %14, align 8
  %262 = load volatile i64, ptr @petrinet_P1_marking_member_0, align 16
  store i64 %262, ptr %15, align 8
  %263 = load i64, ptr %14, align 8
  %264 = load i64, ptr %15, align 8
  %265 = icmp slt i64 %263, %264
  br i1 %265, label %266, label %289

266:                                              ; preds = %260
  %267 = load volatile i32, ptr @petrinet_P1_is_marked, align 4
  %268 = sub nsw i32 %267, 3
  store volatile i32 %268, ptr @petrinet_P1_is_marked, align 4
  %269 = load i64, ptr %14, align 8
  %270 = load i64, ptr %15, align 8
  %271 = sub nsw i64 %269, %270
  store i64 %271, ptr %16, align 8
  %272 = load i64, ptr %14, align 8
  %273 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %274 = add nsw i32 %273, 0
  %275 = sext i32 %274 to i64
  %276 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %275
  store volatile i64 %272, ptr %276, align 8
  %277 = load i64, ptr %15, align 8
  %278 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %279 = add nsw i32 %278, 1
  %280 = sext i32 %279 to i64
  %281 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %280
  store volatile i64 %277, ptr %281, align 8
  %282 = load i64, ptr %16, align 8
  %283 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %284 = add nsw i32 %283, 2
  %285 = sext i32 %284 to i64
  %286 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %285
  store volatile i64 %282, ptr %286, align 8
  %287 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %288 = add nsw i32 %287, 3
  store volatile i32 %288, ptr @petrinet_P3_is_marked, align 4
  br label %289

289:                                              ; preds = %266, %260
  br label %290

290:                                              ; preds = %289, %256, %252, %249
  %291 = load volatile i32, ptr @petrinet_P1_is_marked, align 4
  %292 = icmp sge i32 %291, 3
  br i1 %292, label %293, label %331

293:                                              ; preds = %290
  %294 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %295 = add nsw i32 %294, 3
  %296 = icmp sle i32 %295, 6
  br i1 %296, label %297, label %331

297:                                              ; preds = %293
  %298 = load volatile i64, ptr getelementptr inbounds ([3 x i64], ptr @petrinet_P1_marking_member_0, i64 0, i64 1), align 8
  %299 = load volatile i64, ptr @petrinet_P1_marking_member_0, align 16
  %300 = icmp eq i64 %298, %299
  br i1 %300, label %301, label %331

301:                                              ; preds = %297
  %302 = load volatile i64, ptr getelementptr inbounds ([3 x i64], ptr @petrinet_P1_marking_member_0, i64 0, i64 2), align 16
  store i64 %302, ptr %17, align 8
  %303 = load volatile i64, ptr getelementptr inbounds ([3 x i64], ptr @petrinet_P1_marking_member_0, i64 0, i64 1), align 8
  store i64 %303, ptr %18, align 8
  %304 = load i64, ptr %17, align 8
  %305 = load i64, ptr %18, align 8
  %306 = icmp slt i64 %304, %305
  br i1 %306, label %307, label %330

307:                                              ; preds = %301
  %308 = load volatile i32, ptr @petrinet_P1_is_marked, align 4
  %309 = sub nsw i32 %308, 3
  store volatile i32 %309, ptr @petrinet_P1_is_marked, align 4
  %310 = load i64, ptr %17, align 8
  %311 = load i64, ptr %18, align 8
  %312 = sub nsw i64 %310, %311
  store i64 %312, ptr %19, align 8
  %313 = load i64, ptr %17, align 8
  %314 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %315 = add nsw i32 %314, 0
  %316 = sext i32 %315 to i64
  %317 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %316
  store volatile i64 %313, ptr %317, align 8
  %318 = load i64, ptr %18, align 8
  %319 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %320 = add nsw i32 %319, 1
  %321 = sext i32 %320 to i64
  %322 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %321
  store volatile i64 %318, ptr %322, align 8
  %323 = load i64, ptr %19, align 8
  %324 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %325 = add nsw i32 %324, 2
  %326 = sext i32 %325 to i64
  %327 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %326
  store volatile i64 %323, ptr %327, align 8
  %328 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %329 = add nsw i32 %328, 3
  store volatile i32 %329, ptr @petrinet_P3_is_marked, align 4
  br label %330

330:                                              ; preds = %307, %301
  br label %331

331:                                              ; preds = %330, %297, %293, %290
  %332 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %333 = icmp sge i32 %332, 4
  br i1 %333, label %334, label %376

334:                                              ; preds = %331
  %335 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %336 = add nsw i32 %335, 3
  %337 = icmp sle i32 %336, 6
  br i1 %337, label %338, label %376

338:                                              ; preds = %334
  %339 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  %340 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  %341 = icmp eq i64 %339, %340
  br i1 %341, label %342, label %376

342:                                              ; preds = %338
  %343 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  %344 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %345 = icmp eq i64 %343, %344
  br i1 %345, label %346, label %376

346:                                              ; preds = %342
  %347 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  store i64 %347, ptr %20, align 8
  %348 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  store i64 %348, ptr %21, align 8
  %349 = load i64, ptr %21, align 8
  %350 = load i64, ptr %20, align 8
  %351 = icmp sgt i64 %349, %350
  br i1 %351, label %352, label %375

352:                                              ; preds = %346
  %353 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %354 = sub nsw i32 %353, 4
  store volatile i32 %354, ptr @petrinet_P2_is_marked, align 4
  %355 = load i64, ptr %20, align 8
  %356 = load i64, ptr %21, align 8
  %357 = add nsw i64 %355, %356
  store i64 %357, ptr %22, align 8
  %358 = load i64, ptr %20, align 8
  %359 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %360 = add nsw i32 %359, 0
  %361 = sext i32 %360 to i64
  %362 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %361
  store volatile i64 %358, ptr %362, align 8
  %363 = load i64, ptr %21, align 8
  %364 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %365 = add nsw i32 %364, 1
  %366 = sext i32 %365 to i64
  %367 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %366
  store volatile i64 %363, ptr %367, align 8
  %368 = load i64, ptr %22, align 8
  %369 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %370 = add nsw i32 %369, 2
  %371 = sext i32 %370 to i64
  %372 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %371
  store volatile i64 %368, ptr %372, align 8
  %373 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %374 = add nsw i32 %373, 3
  store volatile i32 %374, ptr @petrinet_P3_is_marked, align 4
  br label %375

375:                                              ; preds = %352, %346
  br label %376

376:                                              ; preds = %375, %342, %338, %334, %331
  %377 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %378 = icmp sge i32 %377, 4
  br i1 %378, label %379, label %421

379:                                              ; preds = %376
  %380 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %381 = add nsw i32 %380, 3
  %382 = icmp sle i32 %381, 6
  br i1 %382, label %383, label %421

383:                                              ; preds = %379
  %384 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  %385 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %386 = icmp eq i64 %384, %385
  br i1 %386, label %387, label %421

387:                                              ; preds = %383
  %388 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  %389 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  %390 = icmp eq i64 %388, %389
  br i1 %390, label %391, label %421

391:                                              ; preds = %387
  %392 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  store i64 %392, ptr %23, align 8
  %393 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  store i64 %393, ptr %24, align 8
  %394 = load i64, ptr %24, align 8
  %395 = load i64, ptr %23, align 8
  %396 = icmp sgt i64 %394, %395
  br i1 %396, label %397, label %420

397:                                              ; preds = %391
  %398 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %399 = sub nsw i32 %398, 4
  store volatile i32 %399, ptr @petrinet_P2_is_marked, align 4
  %400 = load i64, ptr %23, align 8
  %401 = load i64, ptr %24, align 8
  %402 = add nsw i64 %400, %401
  store i64 %402, ptr %25, align 8
  %403 = load i64, ptr %23, align 8
  %404 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %405 = add nsw i32 %404, 0
  %406 = sext i32 %405 to i64
  %407 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %406
  store volatile i64 %403, ptr %407, align 8
  %408 = load i64, ptr %24, align 8
  %409 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %410 = add nsw i32 %409, 1
  %411 = sext i32 %410 to i64
  %412 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %411
  store volatile i64 %408, ptr %412, align 8
  %413 = load i64, ptr %25, align 8
  %414 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %415 = add nsw i32 %414, 2
  %416 = sext i32 %415 to i64
  %417 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %416
  store volatile i64 %413, ptr %417, align 8
  %418 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %419 = add nsw i32 %418, 3
  store volatile i32 %419, ptr @petrinet_P3_is_marked, align 4
  br label %420

420:                                              ; preds = %397, %391
  br label %421

421:                                              ; preds = %420, %387, %383, %379, %376
  %422 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %423 = icmp sge i32 %422, 4
  br i1 %423, label %424, label %466

424:                                              ; preds = %421
  %425 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %426 = add nsw i32 %425, 3
  %427 = icmp sle i32 %426, 6
  br i1 %427, label %428, label %466

428:                                              ; preds = %424
  %429 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  %430 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  %431 = icmp eq i64 %429, %430
  br i1 %431, label %432, label %466

432:                                              ; preds = %428
  %433 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  %434 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %435 = icmp eq i64 %433, %434
  br i1 %435, label %436, label %466

436:                                              ; preds = %432
  %437 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  store i64 %437, ptr %26, align 8
  %438 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  store i64 %438, ptr %27, align 8
  %439 = load i64, ptr %27, align 8
  %440 = load i64, ptr %26, align 8
  %441 = icmp sgt i64 %439, %440
  br i1 %441, label %442, label %465

442:                                              ; preds = %436
  %443 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %444 = sub nsw i32 %443, 4
  store volatile i32 %444, ptr @petrinet_P2_is_marked, align 4
  %445 = load i64, ptr %26, align 8
  %446 = load i64, ptr %27, align 8
  %447 = add nsw i64 %445, %446
  store i64 %447, ptr %28, align 8
  %448 = load i64, ptr %26, align 8
  %449 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %450 = add nsw i32 %449, 0
  %451 = sext i32 %450 to i64
  %452 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %451
  store volatile i64 %448, ptr %452, align 8
  %453 = load i64, ptr %27, align 8
  %454 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %455 = add nsw i32 %454, 1
  %456 = sext i32 %455 to i64
  %457 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %456
  store volatile i64 %453, ptr %457, align 8
  %458 = load i64, ptr %28, align 8
  %459 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %460 = add nsw i32 %459, 2
  %461 = sext i32 %460 to i64
  %462 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %461
  store volatile i64 %458, ptr %462, align 8
  %463 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %464 = add nsw i32 %463, 3
  store volatile i32 %464, ptr @petrinet_P3_is_marked, align 4
  br label %465

465:                                              ; preds = %442, %436
  br label %466

466:                                              ; preds = %465, %432, %428, %424, %421
  %467 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %468 = icmp sge i32 %467, 4
  br i1 %468, label %469, label %511

469:                                              ; preds = %466
  %470 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %471 = add nsw i32 %470, 3
  %472 = icmp sle i32 %471, 6
  br i1 %472, label %473, label %511

473:                                              ; preds = %469
  %474 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  %475 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %476 = icmp eq i64 %474, %475
  br i1 %476, label %477, label %511

477:                                              ; preds = %473
  %478 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  %479 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  %480 = icmp eq i64 %478, %479
  br i1 %480, label %481, label %511

481:                                              ; preds = %477
  %482 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  store i64 %482, ptr %29, align 8
  %483 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  store i64 %483, ptr %30, align 8
  %484 = load i64, ptr %30, align 8
  %485 = load i64, ptr %29, align 8
  %486 = icmp sgt i64 %484, %485
  br i1 %486, label %487, label %510

487:                                              ; preds = %481
  %488 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %489 = sub nsw i32 %488, 4
  store volatile i32 %489, ptr @petrinet_P2_is_marked, align 4
  %490 = load i64, ptr %29, align 8
  %491 = load i64, ptr %30, align 8
  %492 = add nsw i64 %490, %491
  store i64 %492, ptr %31, align 8
  %493 = load i64, ptr %29, align 8
  %494 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %495 = add nsw i32 %494, 0
  %496 = sext i32 %495 to i64
  %497 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %496
  store volatile i64 %493, ptr %497, align 8
  %498 = load i64, ptr %30, align 8
  %499 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %500 = add nsw i32 %499, 1
  %501 = sext i32 %500 to i64
  %502 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %501
  store volatile i64 %498, ptr %502, align 8
  %503 = load i64, ptr %31, align 8
  %504 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %505 = add nsw i32 %504, 2
  %506 = sext i32 %505 to i64
  %507 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %506
  store volatile i64 %503, ptr %507, align 8
  %508 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %509 = add nsw i32 %508, 3
  store volatile i32 %509, ptr @petrinet_P3_is_marked, align 4
  br label %510

510:                                              ; preds = %487, %481
  br label %511

511:                                              ; preds = %510, %477, %473, %469, %466
  %512 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %513 = icmp sge i32 %512, 4
  br i1 %513, label %514, label %556

514:                                              ; preds = %511
  %515 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %516 = add nsw i32 %515, 3
  %517 = icmp sle i32 %516, 6
  br i1 %517, label %518, label %556

518:                                              ; preds = %514
  %519 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %520 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  %521 = icmp eq i64 %519, %520
  br i1 %521, label %522, label %556

522:                                              ; preds = %518
  %523 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %524 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  %525 = icmp eq i64 %523, %524
  br i1 %525, label %526, label %556

526:                                              ; preds = %522
  %527 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  store i64 %527, ptr %32, align 8
  %528 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  store i64 %528, ptr %33, align 8
  %529 = load i64, ptr %33, align 8
  %530 = load i64, ptr %32, align 8
  %531 = icmp sgt i64 %529, %530
  br i1 %531, label %532, label %555

532:                                              ; preds = %526
  %533 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %534 = sub nsw i32 %533, 4
  store volatile i32 %534, ptr @petrinet_P2_is_marked, align 4
  %535 = load i64, ptr %32, align 8
  %536 = load i64, ptr %33, align 8
  %537 = add nsw i64 %535, %536
  store i64 %537, ptr %34, align 8
  %538 = load i64, ptr %32, align 8
  %539 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %540 = add nsw i32 %539, 0
  %541 = sext i32 %540 to i64
  %542 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %541
  store volatile i64 %538, ptr %542, align 8
  %543 = load i64, ptr %33, align 8
  %544 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %545 = add nsw i32 %544, 1
  %546 = sext i32 %545 to i64
  %547 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %546
  store volatile i64 %543, ptr %547, align 8
  %548 = load i64, ptr %34, align 8
  %549 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %550 = add nsw i32 %549, 2
  %551 = sext i32 %550 to i64
  %552 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %551
  store volatile i64 %548, ptr %552, align 8
  %553 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %554 = add nsw i32 %553, 3
  store volatile i32 %554, ptr @petrinet_P3_is_marked, align 4
  br label %555

555:                                              ; preds = %532, %526
  br label %556

556:                                              ; preds = %555, %522, %518, %514, %511
  %557 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %558 = icmp sge i32 %557, 4
  br i1 %558, label %559, label %601

559:                                              ; preds = %556
  %560 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %561 = add nsw i32 %560, 3
  %562 = icmp sle i32 %561, 6
  br i1 %562, label %563, label %601

563:                                              ; preds = %559
  %564 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %565 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  %566 = icmp eq i64 %564, %565
  br i1 %566, label %567, label %601

567:                                              ; preds = %563
  %568 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %569 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  %570 = icmp eq i64 %568, %569
  br i1 %570, label %571, label %601

571:                                              ; preds = %567
  %572 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  store i64 %572, ptr %35, align 8
  %573 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  store i64 %573, ptr %36, align 8
  %574 = load i64, ptr %36, align 8
  %575 = load i64, ptr %35, align 8
  %576 = icmp sgt i64 %574, %575
  br i1 %576, label %577, label %600

577:                                              ; preds = %571
  %578 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %579 = sub nsw i32 %578, 4
  store volatile i32 %579, ptr @petrinet_P2_is_marked, align 4
  %580 = load i64, ptr %35, align 8
  %581 = load i64, ptr %36, align 8
  %582 = add nsw i64 %580, %581
  store i64 %582, ptr %37, align 8
  %583 = load i64, ptr %35, align 8
  %584 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %585 = add nsw i32 %584, 0
  %586 = sext i32 %585 to i64
  %587 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %586
  store volatile i64 %583, ptr %587, align 8
  %588 = load i64, ptr %36, align 8
  %589 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %590 = add nsw i32 %589, 1
  %591 = sext i32 %590 to i64
  %592 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %591
  store volatile i64 %588, ptr %592, align 8
  %593 = load i64, ptr %37, align 8
  %594 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %595 = add nsw i32 %594, 2
  %596 = sext i32 %595 to i64
  %597 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %596
  store volatile i64 %593, ptr %597, align 8
  %598 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %599 = add nsw i32 %598, 3
  store volatile i32 %599, ptr @petrinet_P3_is_marked, align 4
  br label %600

600:                                              ; preds = %577, %571
  br label %601

601:                                              ; preds = %600, %567, %563, %559, %556
  %602 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %603 = icmp sge i32 %602, 4
  br i1 %603, label %604, label %646

604:                                              ; preds = %601
  %605 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %606 = add nsw i32 %605, 3
  %607 = icmp sle i32 %606, 6
  br i1 %607, label %608, label %646

608:                                              ; preds = %604
  %609 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  %610 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  %611 = icmp eq i64 %609, %610
  br i1 %611, label %612, label %646

612:                                              ; preds = %608
  %613 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  %614 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %615 = icmp eq i64 %613, %614
  br i1 %615, label %616, label %646

616:                                              ; preds = %612
  %617 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  store i64 %617, ptr %38, align 8
  %618 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  store i64 %618, ptr %39, align 8
  %619 = load i64, ptr %39, align 8
  %620 = load i64, ptr %38, align 8
  %621 = icmp sgt i64 %619, %620
  br i1 %621, label %622, label %645

622:                                              ; preds = %616
  %623 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %624 = sub nsw i32 %623, 4
  store volatile i32 %624, ptr @petrinet_P2_is_marked, align 4
  %625 = load i64, ptr %38, align 8
  %626 = load i64, ptr %39, align 8
  %627 = add nsw i64 %625, %626
  store i64 %627, ptr %40, align 8
  %628 = load i64, ptr %38, align 8
  %629 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %630 = add nsw i32 %629, 0
  %631 = sext i32 %630 to i64
  %632 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %631
  store volatile i64 %628, ptr %632, align 8
  %633 = load i64, ptr %39, align 8
  %634 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %635 = add nsw i32 %634, 1
  %636 = sext i32 %635 to i64
  %637 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %636
  store volatile i64 %633, ptr %637, align 8
  %638 = load i64, ptr %40, align 8
  %639 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %640 = add nsw i32 %639, 2
  %641 = sext i32 %640 to i64
  %642 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %641
  store volatile i64 %638, ptr %642, align 8
  %643 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %644 = add nsw i32 %643, 3
  store volatile i32 %644, ptr @petrinet_P3_is_marked, align 4
  br label %645

645:                                              ; preds = %622, %616
  br label %646

646:                                              ; preds = %645, %612, %608, %604, %601
  %647 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %648 = icmp sge i32 %647, 4
  br i1 %648, label %649, label %691

649:                                              ; preds = %646
  %650 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %651 = add nsw i32 %650, 3
  %652 = icmp sle i32 %651, 6
  br i1 %652, label %653, label %691

653:                                              ; preds = %649
  %654 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  %655 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %656 = icmp eq i64 %654, %655
  br i1 %656, label %657, label %691

657:                                              ; preds = %653
  %658 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  %659 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  %660 = icmp eq i64 %658, %659
  br i1 %660, label %661, label %691

661:                                              ; preds = %657
  %662 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  store i64 %662, ptr %41, align 8
  %663 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  store i64 %663, ptr %42, align 8
  %664 = load i64, ptr %42, align 8
  %665 = load i64, ptr %41, align 8
  %666 = icmp sgt i64 %664, %665
  br i1 %666, label %667, label %690

667:                                              ; preds = %661
  %668 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %669 = sub nsw i32 %668, 4
  store volatile i32 %669, ptr @petrinet_P2_is_marked, align 4
  %670 = load i64, ptr %41, align 8
  %671 = load i64, ptr %42, align 8
  %672 = add nsw i64 %670, %671
  store i64 %672, ptr %43, align 8
  %673 = load i64, ptr %41, align 8
  %674 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %675 = add nsw i32 %674, 0
  %676 = sext i32 %675 to i64
  %677 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %676
  store volatile i64 %673, ptr %677, align 8
  %678 = load i64, ptr %42, align 8
  %679 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %680 = add nsw i32 %679, 1
  %681 = sext i32 %680 to i64
  %682 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %681
  store volatile i64 %678, ptr %682, align 8
  %683 = load i64, ptr %43, align 8
  %684 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %685 = add nsw i32 %684, 2
  %686 = sext i32 %685 to i64
  %687 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %686
  store volatile i64 %683, ptr %687, align 8
  %688 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %689 = add nsw i32 %688, 3
  store volatile i32 %689, ptr @petrinet_P3_is_marked, align 4
  br label %690

690:                                              ; preds = %667, %661
  br label %691

691:                                              ; preds = %690, %657, %653, %649, %646
  %692 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %693 = icmp sge i32 %692, 4
  br i1 %693, label %694, label %736

694:                                              ; preds = %691
  %695 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %696 = add nsw i32 %695, 3
  %697 = icmp sle i32 %696, 6
  br i1 %697, label %698, label %736

698:                                              ; preds = %694
  %699 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  %700 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  %701 = icmp eq i64 %699, %700
  br i1 %701, label %702, label %736

702:                                              ; preds = %698
  %703 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  %704 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %705 = icmp eq i64 %703, %704
  br i1 %705, label %706, label %736

706:                                              ; preds = %702
  %707 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  store i64 %707, ptr %44, align 8
  %708 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  store i64 %708, ptr %45, align 8
  %709 = load i64, ptr %45, align 8
  %710 = load i64, ptr %44, align 8
  %711 = icmp sgt i64 %709, %710
  br i1 %711, label %712, label %735

712:                                              ; preds = %706
  %713 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %714 = sub nsw i32 %713, 4
  store volatile i32 %714, ptr @petrinet_P2_is_marked, align 4
  %715 = load i64, ptr %44, align 8
  %716 = load i64, ptr %45, align 8
  %717 = add nsw i64 %715, %716
  store i64 %717, ptr %46, align 8
  %718 = load i64, ptr %44, align 8
  %719 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %720 = add nsw i32 %719, 0
  %721 = sext i32 %720 to i64
  %722 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %721
  store volatile i64 %718, ptr %722, align 8
  %723 = load i64, ptr %45, align 8
  %724 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %725 = add nsw i32 %724, 1
  %726 = sext i32 %725 to i64
  %727 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %726
  store volatile i64 %723, ptr %727, align 8
  %728 = load i64, ptr %46, align 8
  %729 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %730 = add nsw i32 %729, 2
  %731 = sext i32 %730 to i64
  %732 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %731
  store volatile i64 %728, ptr %732, align 8
  %733 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %734 = add nsw i32 %733, 3
  store volatile i32 %734, ptr @petrinet_P3_is_marked, align 4
  br label %735

735:                                              ; preds = %712, %706
  br label %736

736:                                              ; preds = %735, %702, %698, %694, %691
  %737 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %738 = icmp sge i32 %737, 4
  br i1 %738, label %739, label %781

739:                                              ; preds = %736
  %740 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %741 = add nsw i32 %740, 3
  %742 = icmp sle i32 %741, 6
  br i1 %742, label %743, label %781

743:                                              ; preds = %739
  %744 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  %745 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %746 = icmp eq i64 %744, %745
  br i1 %746, label %747, label %781

747:                                              ; preds = %743
  %748 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  %749 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  %750 = icmp eq i64 %748, %749
  br i1 %750, label %751, label %781

751:                                              ; preds = %747
  %752 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  store i64 %752, ptr %47, align 8
  %753 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  store i64 %753, ptr %48, align 8
  %754 = load i64, ptr %48, align 8
  %755 = load i64, ptr %47, align 8
  %756 = icmp sgt i64 %754, %755
  br i1 %756, label %757, label %780

757:                                              ; preds = %751
  %758 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %759 = sub nsw i32 %758, 4
  store volatile i32 %759, ptr @petrinet_P2_is_marked, align 4
  %760 = load i64, ptr %47, align 8
  %761 = load i64, ptr %48, align 8
  %762 = add nsw i64 %760, %761
  store i64 %762, ptr %49, align 8
  %763 = load i64, ptr %47, align 8
  %764 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %765 = add nsw i32 %764, 0
  %766 = sext i32 %765 to i64
  %767 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %766
  store volatile i64 %763, ptr %767, align 8
  %768 = load i64, ptr %48, align 8
  %769 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %770 = add nsw i32 %769, 1
  %771 = sext i32 %770 to i64
  %772 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %771
  store volatile i64 %768, ptr %772, align 8
  %773 = load i64, ptr %49, align 8
  %774 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %775 = add nsw i32 %774, 2
  %776 = sext i32 %775 to i64
  %777 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %776
  store volatile i64 %773, ptr %777, align 8
  %778 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %779 = add nsw i32 %778, 3
  store volatile i32 %779, ptr @petrinet_P3_is_marked, align 4
  br label %780

780:                                              ; preds = %757, %751
  br label %781

781:                                              ; preds = %780, %747, %743, %739, %736
  %782 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %783 = icmp sge i32 %782, 4
  br i1 %783, label %784, label %826

784:                                              ; preds = %781
  %785 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %786 = add nsw i32 %785, 3
  %787 = icmp sle i32 %786, 6
  br i1 %787, label %788, label %826

788:                                              ; preds = %784
  %789 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %790 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  %791 = icmp eq i64 %789, %790
  br i1 %791, label %792, label %826

792:                                              ; preds = %788
  %793 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %794 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  %795 = icmp eq i64 %793, %794
  br i1 %795, label %796, label %826

796:                                              ; preds = %792
  %797 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  store i64 %797, ptr %50, align 8
  %798 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  store i64 %798, ptr %51, align 8
  %799 = load i64, ptr %51, align 8
  %800 = load i64, ptr %50, align 8
  %801 = icmp sgt i64 %799, %800
  br i1 %801, label %802, label %825

802:                                              ; preds = %796
  %803 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %804 = sub nsw i32 %803, 4
  store volatile i32 %804, ptr @petrinet_P2_is_marked, align 4
  %805 = load i64, ptr %50, align 8
  %806 = load i64, ptr %51, align 8
  %807 = add nsw i64 %805, %806
  store i64 %807, ptr %52, align 8
  %808 = load i64, ptr %50, align 8
  %809 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %810 = add nsw i32 %809, 0
  %811 = sext i32 %810 to i64
  %812 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %811
  store volatile i64 %808, ptr %812, align 8
  %813 = load i64, ptr %51, align 8
  %814 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %815 = add nsw i32 %814, 1
  %816 = sext i32 %815 to i64
  %817 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %816
  store volatile i64 %813, ptr %817, align 8
  %818 = load i64, ptr %52, align 8
  %819 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %820 = add nsw i32 %819, 2
  %821 = sext i32 %820 to i64
  %822 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %821
  store volatile i64 %818, ptr %822, align 8
  %823 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %824 = add nsw i32 %823, 3
  store volatile i32 %824, ptr @petrinet_P3_is_marked, align 4
  br label %825

825:                                              ; preds = %802, %796
  br label %826

826:                                              ; preds = %825, %792, %788, %784, %781
  %827 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %828 = icmp sge i32 %827, 4
  br i1 %828, label %829, label %871

829:                                              ; preds = %826
  %830 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %831 = add nsw i32 %830, 3
  %832 = icmp sle i32 %831, 6
  br i1 %832, label %833, label %871

833:                                              ; preds = %829
  %834 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %835 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  %836 = icmp eq i64 %834, %835
  br i1 %836, label %837, label %871

837:                                              ; preds = %833
  %838 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %839 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  %840 = icmp eq i64 %838, %839
  br i1 %840, label %841, label %871

841:                                              ; preds = %837
  %842 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  store i64 %842, ptr %53, align 8
  %843 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  store i64 %843, ptr %54, align 8
  %844 = load i64, ptr %54, align 8
  %845 = load i64, ptr %53, align 8
  %846 = icmp sgt i64 %844, %845
  br i1 %846, label %847, label %870

847:                                              ; preds = %841
  %848 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %849 = sub nsw i32 %848, 4
  store volatile i32 %849, ptr @petrinet_P2_is_marked, align 4
  %850 = load i64, ptr %53, align 8
  %851 = load i64, ptr %54, align 8
  %852 = add nsw i64 %850, %851
  store i64 %852, ptr %55, align 8
  %853 = load i64, ptr %53, align 8
  %854 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %855 = add nsw i32 %854, 0
  %856 = sext i32 %855 to i64
  %857 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %856
  store volatile i64 %853, ptr %857, align 8
  %858 = load i64, ptr %54, align 8
  %859 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %860 = add nsw i32 %859, 1
  %861 = sext i32 %860 to i64
  %862 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %861
  store volatile i64 %858, ptr %862, align 8
  %863 = load i64, ptr %55, align 8
  %864 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %865 = add nsw i32 %864, 2
  %866 = sext i32 %865 to i64
  %867 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %866
  store volatile i64 %863, ptr %867, align 8
  %868 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %869 = add nsw i32 %868, 3
  store volatile i32 %869, ptr @petrinet_P3_is_marked, align 4
  br label %870

870:                                              ; preds = %847, %841
  br label %871

871:                                              ; preds = %870, %837, %833, %829, %826
  %872 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %873 = icmp sge i32 %872, 4
  br i1 %873, label %874, label %916

874:                                              ; preds = %871
  %875 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %876 = add nsw i32 %875, 3
  %877 = icmp sle i32 %876, 6
  br i1 %877, label %878, label %916

878:                                              ; preds = %874
  %879 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  %880 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  %881 = icmp eq i64 %879, %880
  br i1 %881, label %882, label %916

882:                                              ; preds = %878
  %883 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  %884 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %885 = icmp eq i64 %883, %884
  br i1 %885, label %886, label %916

886:                                              ; preds = %882
  %887 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  store i64 %887, ptr %56, align 8
  %888 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  store i64 %888, ptr %57, align 8
  %889 = load i64, ptr %57, align 8
  %890 = load i64, ptr %56, align 8
  %891 = icmp sgt i64 %889, %890
  br i1 %891, label %892, label %915

892:                                              ; preds = %886
  %893 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %894 = sub nsw i32 %893, 4
  store volatile i32 %894, ptr @petrinet_P2_is_marked, align 4
  %895 = load i64, ptr %56, align 8
  %896 = load i64, ptr %57, align 8
  %897 = add nsw i64 %895, %896
  store i64 %897, ptr %58, align 8
  %898 = load i64, ptr %56, align 8
  %899 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %900 = add nsw i32 %899, 0
  %901 = sext i32 %900 to i64
  %902 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %901
  store volatile i64 %898, ptr %902, align 8
  %903 = load i64, ptr %57, align 8
  %904 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %905 = add nsw i32 %904, 1
  %906 = sext i32 %905 to i64
  %907 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %906
  store volatile i64 %903, ptr %907, align 8
  %908 = load i64, ptr %58, align 8
  %909 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %910 = add nsw i32 %909, 2
  %911 = sext i32 %910 to i64
  %912 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %911
  store volatile i64 %908, ptr %912, align 8
  %913 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %914 = add nsw i32 %913, 3
  store volatile i32 %914, ptr @petrinet_P3_is_marked, align 4
  br label %915

915:                                              ; preds = %892, %886
  br label %916

916:                                              ; preds = %915, %882, %878, %874, %871
  %917 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %918 = icmp sge i32 %917, 4
  br i1 %918, label %919, label %961

919:                                              ; preds = %916
  %920 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %921 = add nsw i32 %920, 3
  %922 = icmp sle i32 %921, 6
  br i1 %922, label %923, label %961

923:                                              ; preds = %919
  %924 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  %925 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %926 = icmp eq i64 %924, %925
  br i1 %926, label %927, label %961

927:                                              ; preds = %923
  %928 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  %929 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  %930 = icmp eq i64 %928, %929
  br i1 %930, label %931, label %961

931:                                              ; preds = %927
  %932 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  store i64 %932, ptr %59, align 8
  %933 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  store i64 %933, ptr %60, align 8
  %934 = load i64, ptr %60, align 8
  %935 = load i64, ptr %59, align 8
  %936 = icmp sgt i64 %934, %935
  br i1 %936, label %937, label %960

937:                                              ; preds = %931
  %938 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %939 = sub nsw i32 %938, 4
  store volatile i32 %939, ptr @petrinet_P2_is_marked, align 4
  %940 = load i64, ptr %59, align 8
  %941 = load i64, ptr %60, align 8
  %942 = add nsw i64 %940, %941
  store i64 %942, ptr %61, align 8
  %943 = load i64, ptr %59, align 8
  %944 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %945 = add nsw i32 %944, 0
  %946 = sext i32 %945 to i64
  %947 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %946
  store volatile i64 %943, ptr %947, align 8
  %948 = load i64, ptr %60, align 8
  %949 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %950 = add nsw i32 %949, 1
  %951 = sext i32 %950 to i64
  %952 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %951
  store volatile i64 %948, ptr %952, align 8
  %953 = load i64, ptr %61, align 8
  %954 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %955 = add nsw i32 %954, 2
  %956 = sext i32 %955 to i64
  %957 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %956
  store volatile i64 %953, ptr %957, align 8
  %958 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %959 = add nsw i32 %958, 3
  store volatile i32 %959, ptr @petrinet_P3_is_marked, align 4
  br label %960

960:                                              ; preds = %937, %931
  br label %961

961:                                              ; preds = %960, %927, %923, %919, %916
  %962 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %963 = icmp sge i32 %962, 4
  br i1 %963, label %964, label %1006

964:                                              ; preds = %961
  %965 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %966 = add nsw i32 %965, 3
  %967 = icmp sle i32 %966, 6
  br i1 %967, label %968, label %1006

968:                                              ; preds = %964
  %969 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  %970 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  %971 = icmp eq i64 %969, %970
  br i1 %971, label %972, label %1006

972:                                              ; preds = %968
  %973 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  %974 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %975 = icmp eq i64 %973, %974
  br i1 %975, label %976, label %1006

976:                                              ; preds = %972
  %977 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  store i64 %977, ptr %62, align 8
  %978 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  store i64 %978, ptr %63, align 8
  %979 = load i64, ptr %63, align 8
  %980 = load i64, ptr %62, align 8
  %981 = icmp sgt i64 %979, %980
  br i1 %981, label %982, label %1005

982:                                              ; preds = %976
  %983 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %984 = sub nsw i32 %983, 4
  store volatile i32 %984, ptr @petrinet_P2_is_marked, align 4
  %985 = load i64, ptr %62, align 8
  %986 = load i64, ptr %63, align 8
  %987 = add nsw i64 %985, %986
  store i64 %987, ptr %64, align 8
  %988 = load i64, ptr %62, align 8
  %989 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %990 = add nsw i32 %989, 0
  %991 = sext i32 %990 to i64
  %992 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %991
  store volatile i64 %988, ptr %992, align 8
  %993 = load i64, ptr %63, align 8
  %994 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %995 = add nsw i32 %994, 1
  %996 = sext i32 %995 to i64
  %997 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %996
  store volatile i64 %993, ptr %997, align 8
  %998 = load i64, ptr %64, align 8
  %999 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1000 = add nsw i32 %999, 2
  %1001 = sext i32 %1000 to i64
  %1002 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %1001
  store volatile i64 %998, ptr %1002, align 8
  %1003 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1004 = add nsw i32 %1003, 3
  store volatile i32 %1004, ptr @petrinet_P3_is_marked, align 4
  br label %1005

1005:                                             ; preds = %982, %976
  br label %1006

1006:                                             ; preds = %1005, %972, %968, %964, %961
  %1007 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %1008 = icmp sge i32 %1007, 4
  br i1 %1008, label %1009, label %1051

1009:                                             ; preds = %1006
  %1010 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1011 = add nsw i32 %1010, 3
  %1012 = icmp sle i32 %1011, 6
  br i1 %1012, label %1013, label %1051

1013:                                             ; preds = %1009
  %1014 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  %1015 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %1016 = icmp eq i64 %1014, %1015
  br i1 %1016, label %1017, label %1051

1017:                                             ; preds = %1013
  %1018 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  %1019 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  %1020 = icmp eq i64 %1018, %1019
  br i1 %1020, label %1021, label %1051

1021:                                             ; preds = %1017
  %1022 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  store i64 %1022, ptr %65, align 8
  %1023 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  store i64 %1023, ptr %66, align 8
  %1024 = load i64, ptr %66, align 8
  %1025 = load i64, ptr %65, align 8
  %1026 = icmp sgt i64 %1024, %1025
  br i1 %1026, label %1027, label %1050

1027:                                             ; preds = %1021
  %1028 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %1029 = sub nsw i32 %1028, 4
  store volatile i32 %1029, ptr @petrinet_P2_is_marked, align 4
  %1030 = load i64, ptr %65, align 8
  %1031 = load i64, ptr %66, align 8
  %1032 = add nsw i64 %1030, %1031
  store i64 %1032, ptr %67, align 8
  %1033 = load i64, ptr %65, align 8
  %1034 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1035 = add nsw i32 %1034, 0
  %1036 = sext i32 %1035 to i64
  %1037 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %1036
  store volatile i64 %1033, ptr %1037, align 8
  %1038 = load i64, ptr %66, align 8
  %1039 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1040 = add nsw i32 %1039, 1
  %1041 = sext i32 %1040 to i64
  %1042 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %1041
  store volatile i64 %1038, ptr %1042, align 8
  %1043 = load i64, ptr %67, align 8
  %1044 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1045 = add nsw i32 %1044, 2
  %1046 = sext i32 %1045 to i64
  %1047 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %1046
  store volatile i64 %1043, ptr %1047, align 8
  %1048 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1049 = add nsw i32 %1048, 3
  store volatile i32 %1049, ptr @petrinet_P3_is_marked, align 4
  br label %1050

1050:                                             ; preds = %1027, %1021
  br label %1051

1051:                                             ; preds = %1050, %1017, %1013, %1009, %1006
  %1052 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %1053 = icmp sge i32 %1052, 4
  br i1 %1053, label %1054, label %1096

1054:                                             ; preds = %1051
  %1055 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1056 = add nsw i32 %1055, 3
  %1057 = icmp sle i32 %1056, 6
  br i1 %1057, label %1058, label %1096

1058:                                             ; preds = %1054
  %1059 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %1060 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  %1061 = icmp eq i64 %1059, %1060
  br i1 %1061, label %1062, label %1096

1062:                                             ; preds = %1058
  %1063 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %1064 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  %1065 = icmp eq i64 %1063, %1064
  br i1 %1065, label %1066, label %1096

1066:                                             ; preds = %1062
  %1067 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  store i64 %1067, ptr %68, align 8
  %1068 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  store i64 %1068, ptr %69, align 8
  %1069 = load i64, ptr %69, align 8
  %1070 = load i64, ptr %68, align 8
  %1071 = icmp sgt i64 %1069, %1070
  br i1 %1071, label %1072, label %1095

1072:                                             ; preds = %1066
  %1073 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %1074 = sub nsw i32 %1073, 4
  store volatile i32 %1074, ptr @petrinet_P2_is_marked, align 4
  %1075 = load i64, ptr %68, align 8
  %1076 = load i64, ptr %69, align 8
  %1077 = add nsw i64 %1075, %1076
  store i64 %1077, ptr %70, align 8
  %1078 = load i64, ptr %68, align 8
  %1079 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1080 = add nsw i32 %1079, 0
  %1081 = sext i32 %1080 to i64
  %1082 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %1081
  store volatile i64 %1078, ptr %1082, align 8
  %1083 = load i64, ptr %69, align 8
  %1084 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1085 = add nsw i32 %1084, 1
  %1086 = sext i32 %1085 to i64
  %1087 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %1086
  store volatile i64 %1083, ptr %1087, align 8
  %1088 = load i64, ptr %70, align 8
  %1089 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1090 = add nsw i32 %1089, 2
  %1091 = sext i32 %1090 to i64
  %1092 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %1091
  store volatile i64 %1088, ptr %1092, align 8
  %1093 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1094 = add nsw i32 %1093, 3
  store volatile i32 %1094, ptr @petrinet_P3_is_marked, align 4
  br label %1095

1095:                                             ; preds = %1072, %1066
  br label %1096

1096:                                             ; preds = %1095, %1062, %1058, %1054, %1051
  %1097 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %1098 = icmp sge i32 %1097, 4
  br i1 %1098, label %1099, label %1141

1099:                                             ; preds = %1096
  %1100 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1101 = add nsw i32 %1100, 3
  %1102 = icmp sle i32 %1101, 6
  br i1 %1102, label %1103, label %1141

1103:                                             ; preds = %1099
  %1104 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %1105 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  %1106 = icmp eq i64 %1104, %1105
  br i1 %1106, label %1107, label %1141

1107:                                             ; preds = %1103
  %1108 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  %1109 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  %1110 = icmp eq i64 %1108, %1109
  br i1 %1110, label %1111, label %1141

1111:                                             ; preds = %1107
  %1112 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  store i64 %1112, ptr %71, align 8
  %1113 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  store i64 %1113, ptr %72, align 8
  %1114 = load i64, ptr %72, align 8
  %1115 = load i64, ptr %71, align 8
  %1116 = icmp sgt i64 %1114, %1115
  br i1 %1116, label %1117, label %1140

1117:                                             ; preds = %1111
  %1118 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %1119 = sub nsw i32 %1118, 4
  store volatile i32 %1119, ptr @petrinet_P2_is_marked, align 4
  %1120 = load i64, ptr %71, align 8
  %1121 = load i64, ptr %72, align 8
  %1122 = add nsw i64 %1120, %1121
  store i64 %1122, ptr %73, align 8
  %1123 = load i64, ptr %71, align 8
  %1124 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1125 = add nsw i32 %1124, 0
  %1126 = sext i32 %1125 to i64
  %1127 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %1126
  store volatile i64 %1123, ptr %1127, align 8
  %1128 = load i64, ptr %72, align 8
  %1129 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1130 = add nsw i32 %1129, 1
  %1131 = sext i32 %1130 to i64
  %1132 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %1131
  store volatile i64 %1128, ptr %1132, align 8
  %1133 = load i64, ptr %73, align 8
  %1134 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1135 = add nsw i32 %1134, 2
  %1136 = sext i32 %1135 to i64
  %1137 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %1136
  store volatile i64 %1133, ptr %1137, align 8
  %1138 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1139 = add nsw i32 %1138, 3
  store volatile i32 %1139, ptr @petrinet_P3_is_marked, align 4
  br label %1140

1140:                                             ; preds = %1117, %1111
  br label %1141

1141:                                             ; preds = %1140, %1107, %1103, %1099, %1096
  %1142 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %1143 = icmp sge i32 %1142, 4
  br i1 %1143, label %1144, label %1186

1144:                                             ; preds = %1141
  %1145 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1146 = add nsw i32 %1145, 3
  %1147 = icmp sle i32 %1146, 6
  br i1 %1147, label %1148, label %1186

1148:                                             ; preds = %1144
  %1149 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  %1150 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  %1151 = icmp eq i64 %1149, %1150
  br i1 %1151, label %1152, label %1186

1152:                                             ; preds = %1148
  %1153 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  %1154 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  %1155 = icmp eq i64 %1153, %1154
  br i1 %1155, label %1156, label %1186

1156:                                             ; preds = %1152
  %1157 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  store i64 %1157, ptr %74, align 8
  %1158 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  store i64 %1158, ptr %75, align 8
  %1159 = load i64, ptr %75, align 8
  %1160 = load i64, ptr %74, align 8
  %1161 = icmp sgt i64 %1159, %1160
  br i1 %1161, label %1162, label %1185

1162:                                             ; preds = %1156
  %1163 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %1164 = sub nsw i32 %1163, 4
  store volatile i32 %1164, ptr @petrinet_P2_is_marked, align 4
  %1165 = load i64, ptr %74, align 8
  %1166 = load i64, ptr %75, align 8
  %1167 = add nsw i64 %1165, %1166
  store i64 %1167, ptr %76, align 8
  %1168 = load i64, ptr %74, align 8
  %1169 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1170 = add nsw i32 %1169, 0
  %1171 = sext i32 %1170 to i64
  %1172 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %1171
  store volatile i64 %1168, ptr %1172, align 8
  %1173 = load i64, ptr %75, align 8
  %1174 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1175 = add nsw i32 %1174, 1
  %1176 = sext i32 %1175 to i64
  %1177 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %1176
  store volatile i64 %1173, ptr %1177, align 8
  %1178 = load i64, ptr %76, align 8
  %1179 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1180 = add nsw i32 %1179, 2
  %1181 = sext i32 %1180 to i64
  %1182 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %1181
  store volatile i64 %1178, ptr %1182, align 8
  %1183 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1184 = add nsw i32 %1183, 3
  store volatile i32 %1184, ptr @petrinet_P3_is_marked, align 4
  br label %1185

1185:                                             ; preds = %1162, %1156
  br label %1186

1186:                                             ; preds = %1185, %1152, %1148, %1144, %1141
  %1187 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %1188 = icmp sge i32 %1187, 4
  br i1 %1188, label %1189, label %1231

1189:                                             ; preds = %1186
  %1190 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1191 = add nsw i32 %1190, 3
  %1192 = icmp sle i32 %1191, 6
  br i1 %1192, label %1193, label %1231

1193:                                             ; preds = %1189
  %1194 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  %1195 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 2), align 16
  %1196 = icmp eq i64 %1194, %1195
  br i1 %1196, label %1197, label %1231

1197:                                             ; preds = %1193
  %1198 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  %1199 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 1), align 8
  %1200 = icmp eq i64 %1198, %1199
  br i1 %1200, label %1201, label %1231

1201:                                             ; preds = %1197
  %1202 = load volatile i64, ptr getelementptr inbounds ([5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 3), align 8
  store i64 %1202, ptr %77, align 8
  %1203 = load volatile i64, ptr @petrinet_P2_marking_member_0, align 16
  store i64 %1203, ptr %78, align 8
  %1204 = load i64, ptr %78, align 8
  %1205 = load i64, ptr %77, align 8
  %1206 = icmp sgt i64 %1204, %1205
  br i1 %1206, label %1207, label %1230

1207:                                             ; preds = %1201
  %1208 = load volatile i32, ptr @petrinet_P2_is_marked, align 4
  %1209 = sub nsw i32 %1208, 4
  store volatile i32 %1209, ptr @petrinet_P2_is_marked, align 4
  %1210 = load i64, ptr %77, align 8
  %1211 = load i64, ptr %78, align 8
  %1212 = add nsw i64 %1210, %1211
  store i64 %1212, ptr %79, align 8
  %1213 = load i64, ptr %77, align 8
  %1214 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1215 = add nsw i32 %1214, 0
  %1216 = sext i32 %1215 to i64
  %1217 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %1216
  store volatile i64 %1213, ptr %1217, align 8
  %1218 = load i64, ptr %78, align 8
  %1219 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1220 = add nsw i32 %1219, 1
  %1221 = sext i32 %1220 to i64
  %1222 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %1221
  store volatile i64 %1218, ptr %1222, align 8
  %1223 = load i64, ptr %79, align 8
  %1224 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1225 = add nsw i32 %1224, 2
  %1226 = sext i32 %1225 to i64
  %1227 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %1226
  store volatile i64 %1223, ptr %1227, align 8
  %1228 = load volatile i32, ptr @petrinet_P3_is_marked, align 4
  %1229 = add nsw i32 %1228, 3
  store volatile i32 %1229, ptr @petrinet_P3_is_marked, align 4
  br label %1230

1230:                                             ; preds = %1207, %1201
  br label %1231

1231:                                             ; preds = %1230, %1197, %1193, %1189, %1186
  br label %80, !llvm.loop !6

1232:                                             ; preds = %80
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local void @petrinet_init() #0 {
  store volatile i32 3, ptr @petrinet_P1_is_marked, align 4
  store volatile i32 5, ptr @petrinet_P2_is_marked, align 4
  store volatile i32 0, ptr @petrinet_P3_is_marked, align 4
  ret void
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @petrinet_return() #0 {
  %1 = alloca i32, align 4
  %2 = alloca i32, align 4
  store i32 0, ptr %1, align 4
  store i32 0, ptr %2, align 4
  br label %3

3:                                                ; preds = %15, %0
  %4 = load i32, ptr %2, align 4
  %5 = icmp slt i32 %4, 3
  br i1 %5, label %6, label %18

6:                                                ; preds = %3
  %7 = load i32, ptr %2, align 4
  %8 = sext i32 %7 to i64
  %9 = getelementptr inbounds [3 x i64], ptr @petrinet_P1_marking_member_0, i64 0, i64 %8
  %10 = load volatile i64, ptr %9, align 8
  %11 = load i32, ptr %1, align 4
  %12 = sext i32 %11 to i64
  %13 = add nsw i64 %12, %10
  %14 = trunc i64 %13 to i32
  store i32 %14, ptr %1, align 4
  br label %15

15:                                               ; preds = %6
  %16 = load i32, ptr %2, align 4
  %17 = add nsw i32 %16, 1
  store i32 %17, ptr %2, align 4
  br label %3, !llvm.loop !8

18:                                               ; preds = %3
  store i32 0, ptr %2, align 4
  br label %19

19:                                               ; preds = %31, %18
  %20 = load i32, ptr %2, align 4
  %21 = icmp slt i32 %20, 5
  br i1 %21, label %22, label %34

22:                                               ; preds = %19
  %23 = load i32, ptr %2, align 4
  %24 = sext i32 %23 to i64
  %25 = getelementptr inbounds [5 x i64], ptr @petrinet_P2_marking_member_0, i64 0, i64 %24
  %26 = load volatile i64, ptr %25, align 8
  %27 = load i32, ptr %1, align 4
  %28 = sext i32 %27 to i64
  %29 = add nsw i64 %28, %26
  %30 = trunc i64 %29 to i32
  store i32 %30, ptr %1, align 4
  br label %31

31:                                               ; preds = %22
  %32 = load i32, ptr %2, align 4
  %33 = add nsw i32 %32, 1
  store i32 %33, ptr %2, align 4
  br label %19, !llvm.loop !9

34:                                               ; preds = %19
  store i32 0, ptr %2, align 4
  br label %35

35:                                               ; preds = %47, %34
  %36 = load i32, ptr %2, align 4
  %37 = icmp slt i32 %36, 6
  br i1 %37, label %38, label %50

38:                                               ; preds = %35
  %39 = load i32, ptr %2, align 4
  %40 = sext i32 %39 to i64
  %41 = getelementptr inbounds [6 x i64], ptr @petrinet_P3_marking_member_0, i64 0, i64 %40
  %42 = load volatile i64, ptr %41, align 8
  %43 = load i32, ptr %1, align 4
  %44 = sext i32 %43 to i64
  %45 = add nsw i64 %44, %42
  %46 = trunc i64 %45 to i32
  store i32 %46, ptr %1, align 4
  br label %47

47:                                               ; preds = %38
  %48 = load i32, ptr %2, align 4
  %49 = add nsw i32 %48, 1
  store i32 %49, ptr %2, align 4
  br label %35, !llvm.loop !10

50:                                               ; preds = %35
  %51 = load i32, ptr %1, align 4
  %52 = sext i32 %51 to i64
  %53 = icmp eq i64 %52, 0
  %54 = zext i1 %53 to i64
  %55 = select i1 %53, i32 0, i32 -1
  ret i32 %55
}

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main() #0 {
  %1 = alloca i32, align 4
  store i32 0, ptr %1, align 4
  call void @petrinet_main()
  %2 = call i32 @petrinet_return()
  ret i32 %2
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cx8,+fxsr,+mmx,+sse,+sse2,+x87" "tune-cpu"="generic" }

!llvm.ident = !{!0}
!llvm.module.flags = !{!1, !2, !3, !4, !5}

!0 = !{!"clang version 16.0.6 (https://github.com/llvm/llvm-project.git 7cbf1a2591520c2491aa35339f227775f4d3adf6)"}
!1 = !{i32 1, !"wchar_size", i32 4}
!2 = !{i32 8, !"PIC Level", i32 2}
!3 = !{i32 7, !"PIE Level", i32 2}
!4 = !{i32 7, !"uwtable", i32 2}
!5 = !{i32 7, !"frame-pointer", i32 2}
!6 = distinct !{!6, !7}
!7 = !{!"llvm.loop.mustprogress"}
!8 = distinct !{!8, !7}
!9 = distinct !{!9, !7}
!10 = distinct !{!10, !7}
